//! (b) Scenarios: the reference's own test inputs (`crates/mtg-costs-ref/tests/costs`),
//! rebuilt in the engine with the real cards they model and played with `TestGame`; every
//! spell cast and ability activated is compared.

use super::{Opts, Tally};
use mtg_engine::card::CardDef;
use mtg_engine::decision::Answer;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaCost;
use mtg_engine::object::{CastMethod, Characteristics, Zone};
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
        // Trinisphere's ruling: "apply any cost reductions. Finally, apply Trinisphere's
        // effect": Divination {2}{U} reduced to {1}{U}, then raised to {2}{U}.
        ("Trinisphere and Goblin Electromancer on Divination", |t| {
            main_phase(t, P0);
            t.battlefield(P1, "Trinisphere");
            t.battlefield(P0, "Goblin Electromancer");
            t.lands(P0, "Island", 3);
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
        // Power-up abilities the turn their permanent entered: its mana cost less (CR
        // 702.193a), in any order with the other reductions.
        ("Ultron Drone's power-up with two Training Grounds", |t| {
            main_phase(t, P0);
            t.battlefield(P0, "Training Grounds");
            t.battlefield(P0, "Training Grounds");
            t.lands(P0, "Plains", 1);
            let d = t.enter(P0, "Ultron Drone");
            let _ = t.activate(P0, d, 0, &[]);
        }),
        ("Abomination's power-up with Hulk, Gamma Goliath", |t| {
            main_phase(t, P0);
            t.battlefield(P0, "Hulk, Gamma Goliath");
            t.lands(P0, "Forest", 1);
            t.lands(P0, "Mountain", 1);
            let a = t.enter(P0, "Abomination, Terrifying Titan");
            let _ = t.activate(P0, a, 0, &[]);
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
        // total_cost.rs two_electromancers / increases_before_reductions.
        ("two Goblin Electromancers on Divination", |t| {
            main_phase(t, P0);
            t.battlefield(P0, "Goblin Electromancer");
            t.battlefield(P0, "Goblin Electromancer");
            t.lands(P0, "Island", 1);
            let d = t.hand(P0, "Divination");
            cast(t, P0, d, &[]);
        }),
        ("Thalia and Goblin Electromancer on a Lightning Bolt", |t| {
            main_phase(t, P0);
            t.battlefield(P1, "Thalia, Guardian of Thraben");
            t.battlefield(P0, "Goblin Electromancer");
            t.lands(P0, "Mountain", 2);
            let b = t.hand(P0, "Lightning Bolt");
            cast(t, P0, b, &[pl(P1)]);
        }),
        ("Defense Grid and Sapphire Medallion", |t| {
            main_phase(t, P1);
            t.battlefield(P1, "Defense Grid");
            t.battlefield(P0, "Sapphire Medallion");
            t.lands(P0, "Island", 5);
            let c = t.hand(P0, "Opt");
            cast(t, P0, c, &[]);
        }),
        ("Animar with two counters", |t| {
            main_phase(t, P0);
            let a = t.battlefield(P0, "Animar, Soul of Elements");
            counters(t, a, "+1/+1", 2);
            t.lands(P0, "Forest", 2);
            let c = t.hand(P0, "Grizzly Bears");
            cast(t, P0, c, &[]);
        }),
        ("Ugin's Conjurant under Ugin, the Ineffable", |t| {
            main_phase(t, P0);
            let u = t.battlefield(P0, "Ugin, the Ineffable");
            counters(t, u, "loyalty", 4);
            t.lands(P0, "Wastes", 2);
            let c = t.hand(P0, "Ugin's Conjurant");
            let _ = t.cast(P0, c).x(3).try_go();
        }),
        ("Khalni Hydra with green creatures", |t| {
            main_phase(t, P0);
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P0, "Llanowar Elves");
            t.battlefield(P0, "Craw Wurm");
            t.lands(P0, "Forest", 5);
            let c = t.hand(P0, "Khalni Hydra");
            cast(t, P0, c, &[]);
        }),
        ("Edgewalker on a Cleric", |t| {
            main_phase(t, P0);
            t.battlefield(P0, "Edgewalker");
            let c = t.hand(P0, "Soul Warden");
            cast(t, P0, c, &[]);
        }),
        ("Valiant Changeling's capped reduction", |t| {
            main_phase(t, P0);
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P0, "Llanowar Elves");
            t.battlefield(P0, "Hill Giant");
            t.lands(P0, "Plains", 4);
            let c = t.hand(P0, "Valiant Changeling");
            cast(t, P0, c, &[]);
        }),
        ("Grand Arbiter Augustin IV on Azorius Charm", |t| {
            main_phase(t, P0);
            t.battlefield(P0, "Grand Arbiter Augustin IV");
            t.lands(P0, "Plains", 1);
            t.lands(P0, "Island", 1);
            let c = t.hand(P0, "Azorius Charm");
            let _ = t.cast(P0, c).modes(&[1]).try_go();
        }),
        ("Gloom on a white spell", |t| {
            main_phase(t, P0);
            t.battlefield(P1, "Gloom");
            t.battlefield(P1, "Grizzly Bears");
            t.lands(P0, "Plains", 4);
            let c = t.hand(P0, "Swords to Plowshares");
            let b = t.named_on_battlefield("Grizzly Bears")[0];
            cast(t, P0, c, &[o(b)]);
        }),
        ("Kopala taxes a spell targeting a Merfolk", |t| {
            main_phase(t, P0);
            let k = t.battlefield(P1, "Kopala, Warden of Waves");
            t.lands(P0, "Mountain", 3);
            let b = t.hand(P0, "Lightning Bolt");
            cast(t, P0, b, &[o(k)]);
        }),
        ("Terror of the Peaks taxes life", |t| {
            main_phase(t, P0);
            let k = t.battlefield(P1, "Terror of the Peaks");
            t.lands(P0, "Mountain", 1);
            let b = t.hand(P0, "Lightning Bolt");
            cast(t, P0, b, &[o(k)]);
        }),
        ("Spellwild Ouphe reduces a spell targeting it", |t| {
            main_phase(t, P0);
            let k = t.battlefield(P0, "Spellwild Ouphe");
            t.lands(P0, "Forest", 1);
            let b = t.hand(P0, "Titanic Growth");
            cast(t, P0, b, &[o(k)]);
        }),
        // alternative.rs: Fist of Suns, Omniscience, flashback, Catalyst Stone.
        ("Fist of Suns pays {W}{U}{B}{R}{G} for a Craw Wurm", |t| {
            main_phase(t, P0);
            t.battlefield(P0, "Fist of Suns");
            for l in ["Plains", "Island", "Swamp", "Mountain", "Forest"] {
                t.lands(P0, l, 1);
            }
            let c = t.hand(P0, "Craw Wurm");
            let m = alt_method(t, P0, c);
            let _ = t.cast(P0, c).method(m).try_go();
        }),
        ("Omniscience casts Fireball for free", |t| {
            main_phase(t, P0);
            t.battlefield(P0, "Omniscience");
            let c = t.hand(P0, "Fireball");
            let m = alt_method(t, P0, c);
            let _ = t.cast(P0, c).method(m).targets(&[pl(P1)]).try_go();
        }),
        ("Think Twice flashback", |t| {
            main_phase(t, P0);
            t.lands(P0, "Island", 3);
            let c = t.graveyard(P0, "Think Twice");
            let _ = t.cast(P0, c).method(FLASHBACK).try_go();
        }),
        ("Catalyst Stone and Think Twice flashback", |t| {
            main_phase(t, P0);
            t.battlefield(P0, "Catalyst Stone");
            t.lands(P0, "Island", 1);
            let c = t.graveyard(P0, "Think Twice");
            let _ = t.cast(P0, c).method(FLASHBACK).try_go();
        }),
        ("Force of Will's alternative cost under Trinisphere", |t| {
            main_phase(t, P1);
            t.battlefield(P1, "Trinisphere");
            t.lands(P1, "Mountain", 3);
            let bolt = t.hand(P1, "Lightning Bolt");
            let spell = t.cast(P1, bolt).target(P0).go();
            t.hand(P0, "Opt");
            t.lands(P0, "Island", 3);
            let fow = t.hand(P0, "Force of Will");
            let m = alt_method(t, P0, fow);
            let _ = t.cast(P0, fow).method(m).target(spell).try_go();
        }),
        // additional.rs: kicker costs, multikicker with X, buyback.
        ("Comet Storm with X and multikicker", |t| {
            main_phase(t, P0);
            t.lands(P0, "Mountain", 6);
            let c = t.hand(P0, "Comet Storm");
            t.answer(P0, DecisionKind::OptionalCost, Answer::Number(1));
            let _ = t.cast(P0, c).targets(&[pl(P1), pl(P1)]).x(2).try_go();
        }),
        ("Whispers of the Muse with buyback", |t| {
            main_phase(t, P0);
            t.lands(P0, "Island", 6);
            let c = t.hand(P0, "Whispers of the Muse");
            let _ = t.cast(P0, c).kicked(true).try_go();
        }),
        ("Toxic Deluge pays X life", |t| {
            main_phase(t, P0);
            t.lands(P0, "Swamp", 3);
            let c = t.hand(P0, "Toxic Deluge");
            let _ = t.cast(P0, c).x(2).try_go();
        }),
        // payment.rs: Inspiring Statuary tap then sacrifice, Consume Spirit's black X,
        // undaunted.
        (
            "Inspiring Statuary: improvise, then sacrifice the same artifact",
            |t| {
                main_phase(t, P0);
                t.battlefield(P0, "Inspiring Statuary");
                t.battlefield(P0, "Ornithopter");
                t.lands(P0, "Mountain", 1);
                let c = t.hand(P0, "Shrapnel Blast");
                cast(t, P0, c, &[pl(P1)]);
            },
        ),
        ("Consume Spirit with Helm of Awakening", |t| {
            main_phase(t, P0);
            t.battlefield(P1, "Helm of Awakening");
            t.lands(P0, "Swamp", 3);
            t.lands(P0, "Mountain", 1);
            let c = t.hand(P0, "Consume Spirit");
            let _ = t.cast(P0, c).x(2).target(P1).try_go();
        }),
        ("Curtains' Call with undaunted", |t| {
            main_phase(t, P0);
            let a = t.battlefield(P1, "Grizzly Bears");
            let b = t.battlefield(P1, "Hill Giant");
            t.lands(P0, "Swamp", 5);
            let c = t.hand(P0, "Curtains' Call");
            cast(t, P0, c, &[o(a), o(b)]);
        }),
        // Readings 9 and 13 with Phyrexian mana paid with life.
        ("Trinisphere and Gitaxian Probe", |t| {
            main_phase(t, P0);
            t.battlefield(P1, "Trinisphere");
            t.lands(P0, "Wastes", 2);
            let c = t.hand(P0, "Gitaxian Probe");
            cast(t, P0, c, &[pl(P1)]);
        }),
        // Reading 13: Morophon naming Imp reduces Vault Skirge's {B/P} announced as 2 life.
        (
            "Morophon and Vault Skirge's Phyrexian symbol announced as life",
            |t| {
                main_phase(t, P0);
                choose_creature_type(t, P0, "Imp");
                t.enter(P0, "Morophon, the Boundless");
                t.lands(P0, "Wastes", 1);
                let c = t.hand(P0, "Vault Skirge");
                // "How will you pay {B/P}?": either way, {B}, 2 life.
                t.answer(P0, DecisionKind::Option, Answer::Index(2));
                cast(t, P0, c, &[]);
            },
        ),
        // Reading 1: Morophon's colored-only reduction and Aang's spilling one.
        (
            "Morophon and Aang, Master of Elements on Hydroid Krasis",
            |t| {
                main_phase(t, P0);
                choose_creature_type(t, P0, "Hydra");
                t.enter(P0, "Morophon, the Boundless");
                let a = t.battlefield(P0, "Avatar Aang // Aang, Master of Elements");
                mtg_engine::dfc::transform(&mut t.g, a);
                t.g.recompute();
                t.lands(P0, "Wastes", 3);
                let c = t.hand(P0, "Hydroid Krasis");
                let _ = t.cast(P0, c).x(6).try_go();
            },
        ),
        // Reading 1 again: Khalni Hydra's own "{G} less for each green creature you control"
        // spills too (its ruling: an additional generic cost is reduced, "the amount of
        // green mana" first). Morophon first: {1}{G}x8 -> {1}{G}x7 -> {0}; Khalni first:
        // {1} (review of nversion-costs-2).
        ("Morophon, Sphere of Resistance and Khalni Hydra", |t| {
            main_phase(t, P0);
            t.battlefield(P1, "Sphere of Resistance");
            for _ in 0..8 {
                t.battlefield(P0, "Grizzly Bears");
            }
            choose_creature_type(t, P0, "Hydra");
            t.enter(P0, "Morophon, the Boundless");
            let c = t.hand(P0, "Khalni Hydra");
            cast(t, P0, c, &[]);
        }),
        // Morophon's colored reduction and a generic one on {2/color} symbols, which either
        // can take: {0} (Morophon first) or {1}.
        ("Morophon and Etherium Sculptor on Reaper King", |t| {
            main_phase(t, P0);
            choose_creature_type(t, P0, "Scarecrow");
            t.enter(P0, "Morophon, the Boundless");
            t.battlefield(P0, "Etherium Sculptor");
            let c = t.hand(P0, "Reaper King");
            cast(t, P0, c, &[]);
        }),
        // The same, its player choosing the order that leaves {1} to pay.
        ("Khalni Hydra's own reduction applied first", |t| {
            main_phase(t, P0);
            t.battlefield(P1, "Sphere of Resistance");
            for _ in 0..8 {
                t.battlefield(P0, "Grizzly Bears");
            }
            choose_creature_type(t, P0, "Hydra");
            t.enter(P0, "Morophon, the Boundless");
            t.lands(P0, "Forest", 1);
            let c = t.hand(P0, "Khalni Hydra");
            t.answer(P0, DecisionKind::Option, Answer::Index(1));
            cast(t, P0, c, &[]);
        }),
        // The greatest X offered counts what convoke, improvise and delve could pay (their
        // rulings: X is chosen first, then they help pay the total cost).
        ("Chord of Calling's X with convoke", |t| {
            main_phase(t, P0);
            t.lands(P0, "Forest", 3);
            for _ in 0..4 {
                t.battlefield(P0, "Grizzly Bears");
            }
            let c = t.hand(P0, "Chord of Calling");
            cast(t, P0, c, &[]);
        }),
        ("Whir of Invention's X with improvise", |t| {
            main_phase(t, P0);
            t.lands(P0, "Island", 4);
            for _ in 0..4 {
                t.battlefield(P0, "Ornithopter");
            }
            t.library_top(P0, "Memnite");
            let c = t.hand(P0, "Whir of Invention");
            cast(t, P0, c, &[]);
        }),
        ("Logic Knot's X with delve", |t| {
            main_phase(t, P1);
            t.lands(P1, "Mountain", 1);
            let bolt = t.hand(P1, "Lightning Bolt");
            let spell = t.cast(P1, bolt).target(P0).go();
            t.lands(P0, "Island", 2);
            for _ in 0..5 {
                t.graveyard(P0, "Grizzly Bears");
            }
            let c = t.hand(P0, "Logic Knot");
            cast(t, P0, c, &[o(spell)]);
        }),
        // Mana abilities are activated before the cost is paid (CR 601.2g-h): Blood Vassal
        // ("Sacrifice this creature: Add {B}{B}.") pays with its mana, then with its card for
        // delve (item diff-triage-1).
        (VASSAL_DELVED, |t| empty_the_pits(t, P0)),
        // Blood Vassal, tapped for {G} (Cryptolith Rite) and then sacrificed for {B}{B}.
        (VASSAL_TAPPED, |t| {
            main_phase(t, P0);
            t.battlefield(P0, "Cryptolith Rite");
            t.battlefield(P0, "Blood Vassal");
            let c = t.hand(P0, "Phyrexian Rager");
            cast(t, P0, c, &[]);
        }),
        // A card another player owns goes to that player's graveyard (CR 400.3), and Rest in
        // Peace exiles the card instead: only the mana pays.
        ("Empty the Pits's X with P1's Blood Vassal", |t| {
            empty_the_pits(t, P1)
        }),
        (
            "Empty the Pits's X with a Blood Vassal and Rest in Peace",
            |t| {
                t.battlefield(P1, "Rest in Peace");
                empty_the_pits(t, P0);
            },
        ),
        // The creature card in the graveyard could pay for Vault Robber too, but the player
        // exiles the Reckless Barbarian that was sacrificed for its {1}.
        (BARBARIAN_EXILED, |t| {
            main_phase(t, P0);
            let r = t.battlefield(P0, "Vault Robber");
            let b = t.battlefield(P0, "Reckless Barbarian");
            t.graveyard(P0, "Grizzly Bears");
            t.answer_choose_moved(P0, &[o(b)]);
            let _ = t.activate(P0, r, 0, &[]);
        }),
        // Which mana a creature convokes is its controller's choice (CR 702.51a): Fallaji
        // Wayfarer (all colors) pays the {W} the Mountain can't.
        ("Lightning Helix with a Mountain and convoke", |t| {
            main_phase(t, P0);
            t.lands(P0, "Mountain", 1);
            t.battlefield(P0, "Fallaji Wayfarer");
            let c = t.hand(P0, "Lightning Helix");
            cast(t, P0, c, &[pl(P1)]);
        }),
        // "{T}: A player of your choice adds {C}.": the player paying.
        ("Sol Ring with Victory Chimes", |t| {
            main_phase(t, P0);
            t.battlefield(P0, "Victory Chimes");
            t.answer_choose(P0, &[pl(P1)]);
            let c = t.hand(P0, "Sol Ring");
            cast(t, P0, c, &[]);
        }),
        // Hinata makes Fireball cost {1} less for each target and Fireball itself {1} more for
        // each beyond the first: no choice of targets has both the most of the one and the
        // least of the other (item diff-triage-3).
        (FIREBALL, |t| {
            main_phase(t, P0);
            t.battlefield(P0, "Hinata, Dawn-Crowned");
            t.battlefield(P1, "Grizzly Bears");
            t.lands(P0, "Mountain", 3);
            let c = t.hand(P0, "Fireball");
            cast(t, P0, c, &[pl(P1)]);
        }),
        // Elderwood Scion: "Spells you cast that target this creature cost {2} less to cast."
        // Only one of the targets Blaze could have makes X = 4 payable.
        ("Blaze's X with Elderwood Scion", |t| {
            main_phase(t, P0);
            t.battlefield(P1, "Grizzly Bears");
            let scion = t.battlefield(P0, "Elderwood Scion");
            t.lands(P0, "Mountain", 3);
            let c = t.hand(P0, "Blaze");
            t.answer(P0, DecisionKind::X, Answer::Number(4));
            cast(t, P0, c, &[o(scion)]);
        }),
        // Tamiyo's {G/U/P} announced as {U}: the Defilers' {G}{G} takes only the {G}
        // (CR 601.2b, 601.2f).
        (TAMIYO, |t| tamiyo(t, "{U}")),
        ("Tamiyo's {G/U/P} as {G}, two Defilers of Vigor", |t| {
            tamiyo(t, "{G}")
        }),
        // The Phyrexian symbols left open: 4 life and no mana, or {C} and 2 life.
        (OPEN_PHYREXIAN, |t| {
            main_phase(t, P0);
            choose_creature_type(t, P0, "Cleric");
            t.enter(P0, "Morophon, the Boundless");
            t.battlefield(P0, "Helm of Awakening");
            for l in ["Plains", "Swamp", "Mountain", "Wastes"] {
                t.lands(P0, l, 2);
            }
            let c = t.custom(P0, cleric("{B}{B/P}{W/P}{1}{C/W}"), Zone::Hand(P0));
            cast(t, P0, c, &[]);
        }),
    ]
}

/// A greatest X that the targets decide.
const FIREBALL: &str = "Fireball's X with Hinata, Dawn-Crowned";

/// A hybrid Phyrexian symbol announced as the color a reduction doesn't reduce.
const TAMIYO: &str = "Tamiyo's {G/U/P} as {U}, two Defilers of Vigor";

/// Phyrexian symbols whose ways aren't announced, with colored reductions.
const OPEN_PHYREXIAN: &str = "Phyrexian symbols left open, with Morophon";

/// Casts Tamiyo, Compleated Sage ({2}{G}{G/U/P}{U}) with two Defilers of Vigor, 2 life paid
/// for each, and the {G/U/P} announced as `way`.
fn tamiyo(t: &mut TestGame, way: &str) {
    main_phase(t, P0);
    for _ in 0..2 {
        t.battlefield(P0, "Defiler of Vigor");
    }
    for l in ["Forest", "Island", "Wastes"] {
        t.lands(P0, l, 3);
    }
    t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(true));
    t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(true));
    // Its ways: either way, {G}, {U}, 2 life.
    let pick = if way == "{G}" { 1 } else { 2 };
    t.answer(P0, DecisionKind::Option, Answer::Index(pick));
    let c = t.hand(P0, "Tamiyo, Compleated Sage");
    cast(t, P0, c, &[]);
}

/// A 1/1 Cleric with the given mana cost.
fn cleric(cost: &str) -> CardDef {
    CardDef::custom(Characteristics {
        name: "Test Cleric".into(),
        mana_cost: ManaCost::parse(cost),
        card_types: TypeLine::parse("Creature — Cleric").card_types,
        subtypes: TypeLine::parse("Creature — Cleric")
            .subtypes
            .into_iter()
            .collect(),
        power: Some(1),
        toughness: Some(1),
        ..Default::default()
    })
}

/// A permanent sacrificed for its mana, its card then exiled for delve.
const VASSAL_DELVED: &str = "Empty the Pits's X with a Blood Vassal";

/// A permanent tapped for mana, then sacrificed for more.
const VASSAL_TAPPED: &str = "Phyrexian Rager with a Blood Vassal tapped, then sacrificed";

/// A permanent sacrificed for its mana, its card then exiled for another part of the cost.
const BARBARIAN_EXILED: &str = "Vault Robber exiling what its mana sacrificed";

/// Casts Empty the Pits ({X}{X}{B}{B}{B}{B}, delve) with three Forests, two Swamps and a
/// Blood Vassal `owner` owns.
fn empty_the_pits(t: &mut TestGame, owner: PlayerId) {
    main_phase(t, P0);
    t.lands(P0, "Forest", 3);
    t.lands(P0, "Swamp", 2);
    let v = t.battlefield(owner, "Blood Vassal");
    t.g.objects[v.0 as usize].base_controller = P0;
    t.g.dirty = true;
    let c = t.hand(P0, "Empty the Pits");
    cast(t, P0, c, &[]);
}

fn choose_creature_type(t: &mut TestGame, p: PlayerId, ty: &str) {
    let i = mtg_engine::types::subtype_lists()
        .creature
        .iter()
        .position(|c| c == ty)
        .expect("a creature type");
    t.answer(p, DecisionKind::Option, Answer::Index(i));
}

const FLASHBACK: CastMethod = CastMethod::Keyword(KeywordKind::Flashback);

fn alt_method(t: &TestGame, p: PlayerId, card: ObjectId) -> CastMethod {
    t.cast_options(p, card)
        .into_iter()
        .map(|o| o.method)
        .find(|m| matches!(m, CastMethod::Alternative(_) | CastMethod::Free))
        .unwrap_or(CastMethod::Normal)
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
    use serde_json::json;

    /// The one record of the scenario called `label`.
    fn record(label: &str) -> serde_json::Value {
        let (_, build) = scenarios().into_iter().find(|s| s.0 == label).unwrap();
        mtg_engine::costs_export::start();
        build(&mut TestGame::new(2));
        let mut records = mtg_engine::costs_export::finish();
        assert_eq!(records.len(), 1, "{label}");
        records.remove(0)
    }

    /// The fields the comparison finds the engine and the reference to disagree on.
    fn mismatches(rec: &serde_json::Value) -> Vec<String> {
        let out = super::super::compare(rec).unwrap_or_else(|_| panic!("not compared"));
        out.mismatches.into_iter().map(|m| m.field).collect()
    }

    /// `rec` with the engine's payment changed by `f`.
    fn with_payment(
        rec: &serde_json::Value,
        f: &dyn Fn(&mut serde_json::Value),
    ) -> serde_json::Value {
        let mut r = rec.clone();
        f(&mut r["engine"]["payment"]);
        r
    }

    /// A permanent tapped for mana and then sacrificed for more pays (CR 601.2g), whichever
    /// ability it has first; the comparison still tells what each ability made.
    #[test]
    fn a_permanent_tapped_and_then_sacrificed_for_mana_pays() {
        let rec = record(VASSAL_TAPPED);
        let pay = &rec["engine"]["payment"];
        assert_eq!(pay["ok"], json!(true));
        assert_eq!(pay["mana_abilities"].as_array().unwrap().len(), 2);
        assert_eq!(mismatches(&rec), [""; 0]);
        // The abilities swapped: the one that sacrifices makes one mana, the other {B}{B}.
        let swapped = with_payment(&rec, &|p| {
            for a in p["mana_abilities"].as_array_mut().unwrap() {
                a["ability"] = json!(1 - a["ability"].as_u64().unwrap());
            }
        });
        assert_eq!(mismatches(&swapped), ["payment replay"]);
    }

    /// The comparison of a payment whose cards were permanents as it began hides nothing: a
    /// card the engine says was exiled, or doesn't say, is reported.
    #[test]
    fn a_doctored_record_of_the_cards_exiled_for_delve_is_reported() {
        let rec = record(VASSAL_DELVED);
        let pay = &rec["engine"]["payment"];
        let vassal = pay["fed_gone"][0].clone();
        assert!(vassal.is_u64() && pay["permanents_gone"] == json!([vassal]));
        assert_eq!(pay["graveyard_gone"], json!([]));
        assert_eq!(mismatches(&rec), [""; 0]);
        let doctored = |f: &dyn Fn(&mut serde_json::Value)| mismatches(&with_payment(&rec, f));
        let replay = ["payment replay"];
        // The Vassal's card not exiled, an unrelated permanent exiled, a card exiled from the
        // graveyard that wasn't there, and the Vassal not sacrificed at all.
        assert_eq!(doctored(&|p| p["fed_gone"] = json!([])), replay);
        let forest = pay["newly_tapped"][0].clone();
        assert_eq!(doctored(&|p| p["fed_gone"] = json!([forest])), replay);
        assert_eq!(
            doctored(&|p| p["fed_gone"] = json!([vassal, forest])),
            replay
        );
        assert_eq!(doctored(&|p| p["graveyard_gone"] = json!([vassal])), replay);
        assert_eq!(doctored(&|p| p["graveyard_gone"] = json!([999])), replay);
        assert_eq!(doctored(&|p| p["permanents_gone"] = json!([])), replay);
        // A greatest X that ignores the Vassal's card (seed 2,000,860 before the fix).
        let mut r = rec.clone();
        r["engine"]["x_offered"] = json!([0, 1]);
        r["engine"]["x_next"]["x"] = json!(2);
        assert_eq!(mismatches(&r), ["greatest X offered"]);
    }

    /// The same for a cost that exiles a card from the graveyard (Vault Robber).
    #[test]
    fn a_doctored_record_of_the_card_exiled_for_a_cost_is_reported() {
        let rec = record(BARBARIAN_EXILED);
        let pay = &rec["engine"]["payment"];
        let barbarian = pay["fed_gone"][0].clone();
        assert!(barbarian.is_u64() && pay["permanents_gone"] == json!([barbarian]));
        let bears = rec["players"][0]["graveyard"][0]["id"].clone();
        let exiled = |fed: serde_json::Value, there: serde_json::Value| {
            mismatches(&with_payment(&rec, &|p| {
                p["fed_gone"] = fed.clone();
                p["graveyard_gone"] = there.clone();
            }))
        };
        // One of the two cards, never both or none.
        assert_eq!(exiled(json!([barbarian]), json!([])), [""; 0]);
        assert_eq!(exiled(json!([]), json!([bears])), [""; 0]);
        assert_eq!(exiled(json!([]), json!([])), ["payment replay"]);
        assert_eq!(
            exiled(json!([barbarian]), json!([bears])),
            ["payment replay"]
        );
    }

    /// The greatest X is compared with the targets the engine tried (item diff-triage-3): one
    /// it could have offered is reported still.
    #[test]
    fn a_doctored_record_of_a_greatest_x_the_targets_decide_is_reported() {
        let rec = record(FIREBALL);
        assert_eq!(mismatches(&rec), [""; 0]);
        let eng = &rec["engine"];
        assert_eq!(eng["x_offered"][1], json!(3));
        // X = 4, which only the cost changes no one choice of targets has would leave payable.
        assert_eq!(eng["x_next"]["x"], json!(4));
        let tried = eng["x_next"]["by_targets"].as_array().unwrap().clone();
        assert!(!tried.is_empty());
        // An engine that stopped at X = 2.
        let mut r = rec.clone();
        r["engine"]["x_offered"] = json!([0, 2]);
        r["engine"]["x_next"]["x"] = json!(3);
        assert_eq!(mismatches(&r), ["greatest X offered"]);
        // One that didn't look at any targets.
        let mut r = rec.clone();
        r["engine"]["x_next"]
            .as_object_mut()
            .unwrap()
            .remove("by_targets");
        assert_eq!(mismatches(&r), ["greatest X offered"]);
    }

    /// The engine's total with a {G/U/P} announced as {U} taken by a reduction of {G}, as it
    /// was before item diff-triage-3.
    #[test]
    fn a_doctored_record_of_a_reduction_of_the_other_color_is_reported() {
        let rec = record(TAMIYO);
        assert_eq!(mismatches(&rec), [""; 0]);
        let mana = rec["engine"]["total"].to_string();
        let mut r = rec.clone();
        r["engine"]["total"] =
            record("Tamiyo's {G/U/P} as {G}, two Defilers of Vigor")["engine"]["total"].clone();
        assert_ne!(r["engine"]["total"].to_string(), mana);
        assert!(
            mismatches(&r).iter().any(|f| f == "total cost"),
            "{:?}",
            mismatches(&r)
        );
    }

    /// A total that leaves more to pay than another order of the reductions would is reported,
    /// also when the ways of paying Phyrexian symbols are left open.
    #[test]
    fn a_doctored_record_of_a_dearer_order_of_reductions_is_reported() {
        let rec = record(OPEN_PHYREXIAN);
        assert_eq!(mismatches(&rec), [""; 0]);
        let mut r = rec.clone();
        let open = &mut r["engine"]["total_open"];
        let symbols = open["symbols"].as_array_mut().expect("the symbols");
        symbols.push(json!("{1}"));
        assert_eq!(mismatches(&r), ["total cost: order of reductions"]);
    }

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
        // No registered reading explains a disagreement (`known.rs`): Trinisphere doesn't
        // count Gitaxian Probe's {U/P} paid with life, and Morophon doesn't reduce Vault
        // Skirge's {B/P} announced as life, in the engine as in the reference.
        assert_eq!(
            t.readings
                .iter()
                .map(|(k, v)| (k.as_str(), *v))
                .collect::<Vec<_>>(),
            vec![]
        );
    }
}
