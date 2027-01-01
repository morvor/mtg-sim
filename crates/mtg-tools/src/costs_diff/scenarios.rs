//! (b) Scenarios: the reference's own test inputs (`crates/mtg-costs-ref/tests/costs`),
//! rebuilt in the engine with the real cards they model and played with `TestGame`; every
//! spell cast and ability activated is compared.

use super::{Opts, Tally};
use mtg_engine::card::{CardDef, Layout};
use mtg_engine::decision::{Action, Answer, SpecialAction};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaCost;
use mtg_engine::object::{CastMethod, Characteristics, Zone};
use mtg_engine::oracle::{compile, CompileContext};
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
        // "{3}{U}, {T}, Tap X untapped artifacts you control": the Dockhand is tapped for {T},
        // the Heart for X, so neither the Heart's mana nor the Dockhand's tapping for X pays
        // it (CR 118.3, 601.2g-h).
        (ONE_ARTIFACT, |t| {
            main_phase(t, P0);
            let (d, _) = dockhand(t);
            t.answer(P0, DecisionKind::X, Answer::Number(1));
            let _ = t.activate(P0, d, 0, &[]);
        }),
        (TWO_ARTIFACTS, |t| {
            main_phase(t, P0);
            let (d, heart) = dockhand(t);
            t.battlefield(P0, "Plains");
            t.battlefield(P0, "Island");
            let other = t.battlefield(P0, "Convergence of Dominion");
            t.answer_choose(P0, &[o(heart), o(other)]);
            t.answer(P0, DecisionKind::X, Answer::Number(2));
            let _ = t.activate(P0, d, 0, &[]);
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
        // Life paid, and more or less of it lost (CR 118.11, 119.4).
        ("Greed's life doubled by Bloodletter of Aclazotz", |t| {
            main_phase(t, P1);
            t.battlefield(P1, "Bloodletter of Aclazotz");
            let g = t.battlefield(P0, "Greed");
            t.lands(P0, "Swamp", 1);
            t.g.turn.priority = Some(P0);
            t.activate(P0, g, 0, &[]).unwrap();
            assert_eq!(t.life(P0), 16);
        }),
        ("Greed's life paid under Enduring Angel", |t| {
            main_phase(t, P0);
            t.battlefield(P0, "Enduring Angel");
            let g = t.battlefield(P0, "Greed");
            t.lands(P0, "Swamp", 1);
            t.g.players[P0.idx()].life = 2;
            t.activate(P0, g, 0, &[]).unwrap();
            assert_eq!(t.life(P0), 3);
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
        // The same for a spell with convoke too (Teval, Arbiter of Virtue: "Spells you cast have
        // delve."), which the engine doesn't plan (register `default-cost-helpers`): Lotus Petal
        // makes one {G}, and its card is the third mana of X only for the reference.
        (PETAL_NOT_PLANNED, |t| {
            main_phase(t, P0);
            t.battlefield(P0, "Teval, Arbiter of Virtue");
            t.battlefield(P0, "Lotus Petal");
            t.lands(P0, "Forest", 2);
            t.graveyard(P0, "Forest");
            let c = t.hand(P0, "Chord of Calling");
            cast(t, P0, c, &[]);
        }),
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
        // The same with nothing in the graveyard: the payment is planned with the Barbarian's
        // card (item leftovers-dec23-1).
        (BARBARIAN_FED, |t| {
            main_phase(t, P0);
            let r = t.battlefield(P0, "Vault Robber");
            t.battlefield(P0, "Reckless Barbarian");
            let _ = t.activate(P0, r, 0, &[]);
        }),
        // A card discarded for the spell's own cost can be exiled for escape (Underworld
        // Breach's ruling of 2020-01-24), but not one with madness (CR 702.35a: discarded
        // into exile): then there's no third card.
        (
            "Tormenting Voice's escape cost and the card discarded",
            |t| {
                escape_tormenting_voice(t, "Grizzly Bears");
            },
        ),
        (MADNESS_ESCAPE, |t| {
            escape_tormenting_voice(t, "Fiery Temper")
        }),
        // An ability's own sacrifice feeds its graveyard-exile part too (CR 602.2b; no printed
        // card has such an ability): the Bears sacrificed for it and the Barbarian sacrificed
        // for its {1} are the two creature cards.
        (ALTAR, |t| {
            main_phase(t, P0);
            let text = "{1}, Sacrifice a creature, Exile two creature cards from your graveyard: You gain 1 life.";
            let a = made_up(
                t,
                Zone::Battlefield,
                ["Made-up Altar", "{1}", "Artifact", text],
            );
            t.battlefield(P0, "Reckless Barbarian");
            t.battlefield(P0, "Grizzly Bears");
            let _ = t.activate(P0, a, 0, &[]);
        }),
        // Only what the part accepts: a land sacrificed isn't a creature card. (A spell: an
        // ability that can't be paid for isn't activated, and so not recorded.)
        (LAND_SACRIFICED, |t| {
            main_phase(t, P0);
            let text = "As an additional cost to cast this spell, sacrifice a land and exile a creature card from your graveyard.\nYou gain 1 life.";
            let c = made_up(t, Zone::Hand(P0), ["Made-up Rite", "{1}", "Sorcery", text]);
            t.lands(P0, "Forest", 2);
            cast(t, P0, c, &[]);
        }),
        // With delve too, the engine doesn't plan to sacrifice Blood Vassal for the {B} and
        // exile it as the third card (register `default-cost-helpers`); the reference does.
        (VASSAL_NOT_PLANNED, |t| {
            main_phase(t, P0);
            for name in [
                "Underworld Breach",
                "Teval, Arbiter of Virtue",
                "Blood Vassal",
                "Grizzly Bears",
            ] {
                t.battlefield(P0, name);
            }
            t.graveyard(P0, "Forest");
            let c = t.graveyard(P0, "Village Rites");
            let m = CastMethod::Keyword(KeywordKind::Escape);
            let _ = t.cast(P0, c).method(m).try_go();
        }),
        // Memnite's escape cost of {0} and three other cards, two of them there: without a
        // mana payment Blood Vassal can't be sacrificed for mana to be the third (CR 601.2g).
        // With Sphere of Resistance it costs {1}, which the Vassal pays.
        (VASSAL_WITHOUT_MANA, |t| escape_memnite(t, "Forest")),
        (VASSAL_FED, |t| escape_memnite(t, "Sphere of Resistance")),
        // The same with delve (Teval, Arbiter of Virtue: "Spells you cast have delve."): the
        // {1} can't be paid by exiling the card discarded.
        (MADNESS_DELVE, |t| {
            main_phase(t, P0);
            t.battlefield(P0, "Teval, Arbiter of Virtue");
            t.lands(P0, "Mountain", 1);
            t.hand(P0, "Fiery Temper");
            let c = t.hand(P0, "Tormenting Voice");
            cast(t, P0, c, &[]);
        }),
        // The halves of hybrid symbols are announced before the reductions (CR 601.2b, f;
        // register `hybrid-half-for-a-reduction`): with "costs {1} less", {2/U}{2/R}{2/W}
        // costs {1}{R}{W}, {U}{1}{W}, {U}{R}{1}, {U}{R}{W}, ...
        (SWEEP, |t| {
            main_phase(t, P0);
            t.battlefield(P0, "Stormcatch Mentor");
            t.lands(P0, "Island", 2);
            t.lands(P0, "Mountain", 2);
            let b = t.battlefield(P1, "Grizzly Bears");
            let c = t.hand(P0, "Riverwheel Sweep");
            cast(t, P0, c, &[o(b)]);
        }),
        // No reduction: every announcement is open.
        (SWEEP_UNREDUCED, |t| {
            main_phase(t, P0);
            t.lands(P0, "Island", 3);
            t.lands(P0, "Mountain", 2);
            let b = t.battlefield(P1, "Grizzly Bears");
            let c = t.hand(P0, "Riverwheel Sweep");
            cast(t, P0, c, &[o(b)]);
        }),
        // Hybrid and Phyrexian symbols in one cost (no printed card has both).
        (HYBRID_AND_PHYREXIAN, |t| {
            main_phase(t, P0);
            t.lands(P0, "Plains", 2);
            t.lands(P0, "Island", 1);
            let card = ["Made-up Sweep", "{2/W}{U/P}", "Sorcery", "You gain 1 life."];
            let c = made_up(t, Zone::Hand(P0), card);
            cast(t, P0, c, &[]);
        }),
        // The same with a colored reduction ("Cleric spells you cast cost {W}{B} less"): {R} is
        // left, or {W/P}.
        (HYBRID_AND_PHYREXIAN_REDUCED, |t| {
            main_phase(t, P0);
            t.battlefield(P0, "Edgewalker");
            t.lands(P0, "Mountain", 1);
            let card = ["Made-up Cleric", "{R/W}{W/P}", "Creature — Cleric", ""];
            let c = made_up(t, Zone::Hand(P0), card);
            cast(t, P0, c, &[]);
        }),
        // A colored reduction ("cost {B}{R} less") takes one {R/W}.
        ("Ragemonger and Boros Reckoner", |t| {
            main_phase(t, P0);
            t.battlefield(P0, "Ragemonger");
            t.lands(P0, "Plains", 2);
            let c = t.hand(P0, "Boros Reckoner");
            cast(t, P0, c, &[]);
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
        // Four mana would pay for X = 4, but not as though it had flash (CR 601.3b, 601.2e).
        (SCRUTINY, |t| {
            t.set_step(P0, Step::Upkeep);
            t.lands(P0, "Island", 6);
            let c = t.hand(P0, "Silver Scrutiny");
            cast(t, P0, c, &[]);
        }),
        // "Pay 1 life: Add {C}. Activate only once each turn." (CR 602.5b): with that {C} in
        // the pool, and still to be had.
        (TRANSLATOR_USED, |t| {
            main_phase(t, P0);
            let k = t.battlefield(P0, "Kozilek's Translator");
            t.lands(P0, "Mountain", 3);
            t.activate(P0, k, 0, &[]).expect("a mana ability");
            let c = t.hand(P0, "Blaze");
            cast(t, P0, c, &[pl(P1)]);
        }),
        (TRANSLATOR, |t| {
            main_phase(t, P0);
            t.battlefield(P0, "Kozilek's Translator");
            t.lands(P0, "Mountain", 3);
            let c = t.hand(P0, "Blaze");
            cast(t, P0, c, &[pl(P1)]);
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
        // Simian Spirit Guide: "Exile this card from your hand: Add {R}."
        (SPIRIT_GUIDE, |t| {
            main_phase(t, P0);
            t.hand(P0, "Simian Spirit Guide");
            let b = t.hand(P0, "Lightning Bolt");
            cast(t, P0, b, &[pl(P1)]);
        }),
        // Dream Devourer: "Each nonland card in your hand without foretell has foretell. Its
        // foretell cost is equal to its mana cost reduced by {2}." {X}{R}{R} with X = 3 is
        // {1}{R}{R} (CR 107.4b).
        (FORETOLD_X, |t| {
            main_phase(t, P0);
            t.battlefield(P0, "Dream Devourer");
            t.lands(P0, "Mountain", 3);
            let card = t.hand(P0, "Rolling Thunder");
            t.g.turn.priority = Some(P0);
            let foretell = Action::Special(SpecialAction::Foretell { card });
            let _ = t.g.perform_action(P0, foretell);
            t.advance_to(P1, Step::Upkeep);
            t.advance_to(P0, Step::PrecombatMain);
            let c = t.g.current(card);
            let m = CastMethod::Keyword(KeywordKind::Foretell);
            let _ = t.cast(P0, c).method(m).x(3).target(P1).try_go();
        }),
    ]
}

/// Mana of a card in the hand, which the reference doesn't know.
const SPIRIT_GUIDE: &str = "Lightning Bolt with only a Simian Spirit Guide in hand";

/// A reduction of a cost with {X} in it that takes off what X stands for.
const FORETOLD_X: &str = "Rolling Thunder foretold with Dream Devourer, X = 3";

/// A greatest X that the targets decide.
const FIREBALL: &str = "Fireball's X with Hinata, Dawn-Crowned";

/// A greatest X that the permission to cast the spell decides.
const SCRUTINY: &str = "Silver Scrutiny's X as though it had flash";

/// A greatest X with a mana ability that may be activated once each turn.
const TRANSLATOR: &str = "Blaze's X with Kozilek's Translator";
const TRANSLATOR_USED: &str = "Blaze's X after Kozilek's Translator's ability";

/// A hybrid Phyrexian symbol announced as the color a reduction doesn't reduce.
const TAMIYO: &str = "Tamiyo's {G/U/P} as {U}, two Defilers of Vigor";

/// Phyrexian symbols whose ways aren't announced, with colored reductions.
const OPEN_PHYREXIAN: &str = "Phyrexian symbols left open, with Morophon";

/// A cost that taps its source and another permanent, which could also make the cost's mana.
const ONE_ARTIFACT: &str = "Merchant's Dockhand with X = 1 and a Coldsteel Heart";
const TWO_ARTIFACTS: &str = "Merchant's Dockhand with X = 2 and a Coldsteel Heart";

/// Merchant's Dockhand, a Coldsteel Heart that makes {R}, three Islands and a Plains: the
/// Dockhand and the Heart.
fn dockhand(t: &mut TestGame) -> (ObjectId, ObjectId) {
    t.battlefield(P0, "Island");
    let d = t.battlefield(P0, "Merchant's Dockhand");
    t.battlefield(P0, "Island");
    let heart = t.battlefield(P0, "Coldsteel Heart");
    t.g.objects[heart.0 as usize].choices.color = Some(Color::Red);
    t.g.dirty = true;
    t.battlefield(P0, "Island");
    t.battlefield(P0, "Plains");
    (d, heart)
}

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

/// The same for a spell that convoke may help pay for: a payment only the reference finds.
const PETAL_NOT_PLANNED: &str = "Chord of Calling's X with delve and a Lotus Petal";

/// A permanent tapped for mana, then sacrificed for more.
const VASSAL_TAPPED: &str = "Phyrexian Rager with a Blood Vassal tapped, then sacrificed";

/// A permanent sacrificed for its mana, its card then exiled for another part of the cost.
const BARBARIAN_EXILED: &str = "Vault Robber exiling what its mana sacrificed";

/// The same with no other card in the graveyard.
const BARBARIAN_FED: &str = "Vault Robber with an empty graveyard";

const MADNESS_DELVE: &str = "Tormenting Voice with delve and a discarded card with madness";
const MADNESS_ESCAPE: &str = "Tormenting Voice's escape cost and a discarded card with madness";

/// A cost that only the reference calls payable.
const VASSAL_NOT_PLANNED: &str = "Village Rites's escape cost with delve and a Blood Vassal";

/// A card a mana ability would put into the graveyard, for a cost without mana and with.
const VASSAL_WITHOUT_MANA: &str = "Memnite's escape cost and a Blood Vassal";
const VASSAL_FED: &str = "Memnite's escape cost of {1} and a Blood Vassal";

/// A made-up ability whose sacrifice feeds its graveyard-exile part, and a spell whose can't.
const ALTAR: &str = "An ability that exiles the creature it sacrifices";
const LAND_SACRIFICED: &str = "A spell that can't exile the land it sacrifices";

const HYBRID_AND_PHYREXIAN: &str = "A hybrid and a Phyrexian symbol";
const HYBRID_AND_PHYREXIAN_REDUCED: &str = "A hybrid and a Phyrexian symbol with Edgewalker";

/// Hybrid symbols with a generic half and a generic reduction, and without one.
const SWEEP: &str = "Riverwheel Sweep with Stormcatch Mentor";
const SWEEP_UNREDUCED: &str = "Riverwheel Sweep";

/// Gives P0 a made-up card (`[name, mana cost, type line, Oracle text]`) in `zone`, for what
/// no printed card does.
fn made_up(t: &mut TestGame, zone: Zone, [name, cost, types, text]: [&str; 4]) -> ObjectId {
    let line = TypeLine::parse(types);
    let compiled = compile(
        text,
        &CompileContext {
            card_name: name,
            full_name: name,
            type_line: &line,
            layout: Layout::Normal,
            face_index: 0,
            keywords: &[],
            power: None,
            toughness: None,
        },
    );
    assert!(compiled.unsupported.is_empty(), "{name}");
    let mana_cost = ManaCost::parse(cost);
    let def = CardDef::custom(Characteristics {
        name: name.into(),
        colors: mana_cost.as_ref().map_or(ColorSet::NONE, |m| m.colors()),
        mana_cost,
        card_types: line.card_types,
        subtypes: line.subtypes.into_iter().collect(),
        abilities: compiled.abilities,
        rules_text: text.into(),
        ..Default::default()
    });
    t.custom(P0, def, zone)
}

/// Tries Tormenting Voice ("As an additional cost to cast this spell, discard a card.")
/// with Underworld Breach's escape (three other cards from the graveyard), two other cards
/// there and `hand` in hand.
fn escape_tormenting_voice(t: &mut TestGame, hand: &str) {
    main_phase(t, P0);
    t.battlefield(P0, "Underworld Breach");
    t.lands(P0, "Mountain", 2);
    let c = t.graveyard(P0, "Tormenting Voice");
    for _ in 0..2 {
        t.graveyard(P0, "Forest");
    }
    t.hand(P0, hand);
    let m = CastMethod::Keyword(KeywordKind::Escape);
    let _ = t.cast(P0, c).method(m).try_go();
}

/// Tries Memnite ({0}) with Underworld Breach's escape, two other cards there, with a Blood
/// Vassal and `other` on the battlefield.
fn escape_memnite(t: &mut TestGame, other: &str) {
    main_phase(t, P0);
    for name in ["Underworld Breach", "Blood Vassal", other] {
        t.battlefield(P0, name);
    }
    let c = t.graveyard(P0, "Memnite");
    for _ in 0..2 {
        t.graveyard(P0, "Forest");
    }
    let m = CastMethod::Keyword(KeywordKind::Escape);
    let _ = t.cast(P0, c).method(m).try_go();
}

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

    /// The greatest X offered can be less than the spell's cost allows: one the permission to
    /// cast it rules out (CR 601.2e), which the record says; and a mana ability makes mana no
    /// more often than it can be activated (CR 602.5b).
    #[test]
    fn a_greatest_x_isnt_judged_by_mana_that_cant_be_had_or_spent() {
        let greatest = |label: &str| {
            let (_, build) = scenarios().into_iter().find(|s| s.0 == label).unwrap();
            mtg_engine::costs_export::start();
            build(&mut TestGame::new(2));
            let rec = mtg_engine::costs_export::finish().pop().expect("a record");
            assert_eq!(rec["kind"], json!("cast"), "{label}");
            assert_eq!(rec["engine"]["payment"]["ok"], json!(true), "{label}");
            assert_eq!(rec["engine"]["x_offered"], json!([0, 3]), "{label}");
            assert_eq!(rec["engine"]["x_next"]["x"], json!(4), "{label}");
            assert_eq!(mismatches(&rec), [""; 0], "{label}");
            rec
        };
        // What the engine says ruled X = 4 out is all that explains it.
        let mut rec = greatest(SCRUTINY);
        let next = &mut rec["engine"]["x_next"];
        assert_eq!(next["cost_payable"], json!(true));
        assert_eq!(next["other_ok"], json!(false));
        next["other_ok"] = json!(true);
        assert_eq!(mismatches(&rec), ["greatest X offered"]);
        for label in [TRANSLATOR, TRANSLATOR_USED] {
            let mut rec = greatest(label);
            assert_eq!(rec["engine"]["x_next"]["cost_payable"], json!(false));
            // An engine that stopped at X = 1, which the lands alone pay for.
            rec["engine"]["x_offered"] = json!([0, 1]);
            rec["engine"]["x_next"]["x"] = json!(2);
            assert_eq!(mismatches(&rec), ["greatest X offered"], "{label}");
        }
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

    /// A discarded card that something puts elsewhere than into the graveyard is exported so:
    /// without the mark the reference would exile it and call the cost payable.
    #[test]
    fn a_discarded_card_with_madness_doesnt_reach_the_graveyard() {
        let unmarked = |label: &str| {
            let rec = record(label);
            let mark =
                |r: &serde_json::Value| r["players"][0]["hand"][0]["not_to_graveyard"].clone();
            assert_eq!(mark(&rec), json!(true), "{label}");
            assert_eq!(rec["engine"]["can_pay"], json!(false), "{label}");
            assert_eq!(mismatches(&rec), [""; 0], "{label}");
            let mut r = rec.clone();
            r["players"][0]["hand"][0]["not_to_graveyard"] = json!(false);
            super::super::compare(&r).unwrap_or_else(|_| panic!("not compared"))
        };
        let fields = |out: &super::super::Outcome| -> Vec<String> {
            out.mismatches.iter().map(|m| m.field.clone()).collect()
        };
        assert_eq!(fields(&unmarked(MADNESS_ESCAPE)), ["payable", "paid"]);
        // With delve only the engine's check is reported: its payment exiled nothing for
        // delve, which counts as the player's choice.
        let out = unmarked(MADNESS_DELVE);
        assert_eq!(fields(&out), ["payable"]);
        assert_eq!(
            out.partial,
            ["paid: the player's convoke, improvise or delve choices left the cost unpayable"]
        );
    }

    /// Mana of a card in the hand (CR 113.6, 605.3a) is a resource the reference doesn't know,
    /// and named as such: without it, a payment made with it would be a disagreement.
    #[test]
    fn a_payment_with_a_card_in_the_hand_isnt_judged() {
        let rec = record(SPIRIT_GUIDE);
        assert_eq!(rec["engine"]["payment"]["ok"], json!(true));
        let out = super::super::compare(&rec).unwrap_or_else(|_| panic!("not compared"));
        assert!(out.mismatches.is_empty());
        assert_eq!(
            out.partial,
            ["paid: resources the reference doesn't model may have paid"]
        );
        let mut r = rec.clone();
        r["omitted"] = json!([]);
        assert_eq!(mismatches(&r), ["paid"]);
    }

    /// "Its foretell cost is equal to its mana cost reduced by {2}" of {X}{R}{R} takes off
    /// what X stands for (CR 107.4b, 601.2f): with X = 3 the total is {1}{R}{R}, and X = 4 can't
    /// be paid with three Mountains.
    #[test]
    fn a_reduction_of_an_alternative_cost_with_x_is_compared() {
        let rec = record(FORETOLD_X);
        assert_eq!(rec["engine"]["payment"]["ok"], json!(true));
        assert_eq!(rec["engine"]["x_offered"][1], json!(3));
        assert_eq!(rec["engine"]["x_next"]["cost_payable"], json!(false));
        assert_eq!(mismatches(&rec), [""; 0]);
        // Were it a reduction by {1}, the total would differ.
        let mut r = rec.clone();
        let effects = r["effects"].as_array_mut().unwrap();
        assert_eq!(effects.len(), 1);
        effects[0]["amount"] = json!(1);
        assert!(mismatches(&r).contains(&"total cost".to_string()));
    }

    /// What a cost taps besides its source isn't tapped for the cost's mana, and its source
    /// isn't among what it taps besides (CR 118.3, 601.2g-h); the payment recorded is the one
    /// made, not what an attempt taken back activated.
    #[test]
    fn what_a_cost_taps_with_its_source_doesnt_make_its_mana() {
        // The Dockhand, the artifacts and four lands.
        for (label, tapped) in [(ONE_ARTIFACT, 6), (TWO_ARTIFACTS, 7)] {
            let rec = record(label);
            let pay = &rec["engine"]["payment"];
            assert_eq!(pay["ok"], json!(true), "{label}");
            let by_mana = pay["mana_abilities"].as_array().unwrap();
            assert_eq!(by_mana.len(), 4, "{label}");
            let (d, heart) = dockhand(&mut TestGame::new(2));
            assert!(by_mana.iter().all(|a| a["source"] != json!(heart.0)));
            let all = pay["newly_tapped"].as_array().unwrap();
            assert_eq!(all.len(), tapped, "{label}");
            assert!(all.contains(&json!(d.0)) && all.contains(&json!(heart.0)));
            assert_eq!(mismatches(&rec), [""; 0], "{label}");
        }
    }

    /// Mana abilities are activated only for a cost with a mana payment (CR 601.2g), whatever
    /// the reference would do: an engine that activated one for {0} is reported.
    #[test]
    fn a_cost_without_mana_is_paid_without_mana_abilities() {
        let rec = record(VASSAL_WITHOUT_MANA);
        assert_eq!(rec["engine"]["can_pay"], json!(false));
        assert_eq!(rec["engine"]["payment"]["ok"], json!(false));
        assert_eq!(mismatches(&rec), [""; 0]);
        let fed = record(VASSAL_FED);
        let pay = &fed["engine"]["payment"];
        assert_eq!(pay["ok"], json!(true));
        assert_eq!(pay["fed_gone"], pay["permanents_gone"]);
        assert_eq!(pay["fed_gone"].as_array().unwrap().len(), 1);
        assert_eq!(mismatches(&fed), [""; 0]);
        let mut r = rec.clone();
        r["engine"]["payment"]["ok"] = json!(true);
        assert_eq!(mismatches(&r), ["paid"]);
    }

    /// That the engine doesn't offer a cost it plans no payment for is left out of the
    /// comparison, but only where the export says the reference may find such a payment.
    #[test]
    fn a_cost_the_engine_plans_no_payment_for_is_left_out() {
        let rec = record(VASSAL_NOT_PLANNED);
        assert_eq!(rec["graveyard_widened"], json!(true));
        assert_eq!(rec["engine"]["can_pay"], json!(false));
        let out = super::super::compare(&rec).unwrap_or_else(|_| panic!("not compared"));
        assert!(out.mismatches.is_empty());
        assert_eq!(out.partial, ["payable: graveyard-exile candidates widened"]);
        let mut r = rec.clone();
        r["graveyard_widened"] = json!(false);
        assert_eq!(mismatches(&r), ["payable"]);
    }

    /// The same for the greatest X of a spell with delve that convoke may help pay for. With
    /// delve alone the engine plans such a payment, and its X is compared.
    #[test]
    fn an_x_the_engine_plans_no_payment_for_is_left_out() {
        let rec = record(PETAL_NOT_PLANNED);
        assert_eq!(rec["graveyard_widened"], json!(true));
        assert_eq!(rec["engine"]["x_offered"], json!([0, 2]));
        let out = super::super::compare(&rec).unwrap_or_else(|_| panic!("not compared"));
        assert!(out.mismatches.is_empty());
        assert_eq!(
            out.partial,
            ["X offered: graveyard-exile candidates widened"]
        );
        let mut r = rec.clone();
        r["graveyard_widened"] = json!(false);
        assert_eq!(mismatches(&r), ["greatest X offered"]);
        let planned = record(VASSAL_DELVED);
        assert_eq!(planned["graveyard_widened"], json!(false));
        assert_eq!(mismatches(&planned), [""; 0]);
    }

    /// The tags name what a graveyard-exile part of an ability takes, the cards its own
    /// sacrifice puts there included, and nothing the part doesn't accept: both directions of
    /// "payable" and "paid" are compared.
    #[test]
    fn a_card_an_abilitys_own_sacrifice_feeds_is_tagged() {
        // `rec` with the tags of its graveyard-exile parts taken from the permanents called
        // `name`, or given to them.
        let retag = |rec: &serde_json::Value, name: &str, add: bool| {
            let mut r = rec.clone();
            let specs = [&rec["base"], &rec["own_additional"][0], &rec["total_spec"]];
            let parts = specs.iter().filter_map(|c| c["other"].as_array()).flatten();
            let exile: Vec<_> = parts
                .map(|o| o["exile_graveyard"].clone())
                .filter(|t| t.is_string())
                .collect();
            assert_eq!(exile.len(), 2);
            for p in r["permanents"].as_array_mut().unwrap() {
                if p["name"] == name {
                    let tags = p["tags"].as_array_mut().unwrap();
                    assert_eq!(tags.iter().any(|t| exile.contains(t)), !add);
                    tags.retain(|t| !exile.contains(t));
                    tags.extend(exile.iter().filter(|_| add).cloned());
                }
            }
            r
        };
        let rec = record(ALTAR);
        assert_eq!(rec["graveyard_widened"], json!(false));
        let exiled = rec["engine"]["payment"]["fed_gone"].as_array().unwrap();
        assert_eq!(exiled.len(), 2);
        assert_eq!(mismatches(&rec), [""; 0]);
        assert_eq!(mismatches(&retag(&rec, "Grizzly Bears", false)), ["paid"]);
        let rec = record(LAND_SACRIFICED);
        assert_eq!(rec["graveyard_widened"], json!(false));
        assert_eq!(rec["engine"]["can_pay"], json!(false));
        assert_eq!(mismatches(&rec), [""; 0]);
        let r = retag(&rec, "Forest", true);
        assert_eq!(mismatches(&r), ["payable", "paid"]);
    }

    /// Every announcement of the hybrid halves must be offered: an engine that doesn't
    /// offer one is reported.
    #[test]
    fn hybrid_halves_the_engine_doesnt_offer_are_reported() {
        let field = [super::super::HYBRID_FIELD];
        let open = |rec: &serde_json::Value, totals: &[&[&str]]| {
            let mut r = rec.clone();
            let one = r["engine"]["totals_open"][0].clone();
            let with = |symbols: &&[&str]| {
                let mut t = one.clone();
                t["symbols"] = json!(symbols);
                t
            };
            r["engine"]["totals_open"] = totals.iter().map(with).collect();
            r
        };
        let rec = record(SWEEP);
        let out = super::super::compare(&rec).unwrap_or_else(|_| panic!("not compared"));
        assert_eq!(out.by_kind.get("hybrid halves offered"), Some(&1));
        assert_eq!(mismatches(&rec), [""; 0]);
        // Each total left out is seen.
        let all = rec["engine"]["totals_open"].as_array().unwrap().clone();
        assert!(all.len() > 1, "{all:?}");
        for i in 0..all.len() {
            let mut r = rec.clone();
            r["engine"]["totals_open"].as_array_mut().unwrap().remove(i);
            assert_eq!(mismatches(&r), field, "without {}", all[i]);
        }
        // The engine until Dec 23: the {1} taken from the first symbol.
        let r = open(&rec, &[&["{1}", "{2/R}", "{2/W}"]]);
        assert_eq!(mismatches(&r), field);
        // Without a reduction one total leaves every half open.
        let rec = record(SWEEP_UNREDUCED);
        assert_eq!(mismatches(&rec), [""; 0]);
        let r = open(&rec, &[&["{U}", "{2/R}", "{2/W}"]]);
        assert_eq!(mismatches(&r), field);
        // The same with a Phyrexian symbol in the cost, however it's paid.
        let rec = record(HYBRID_AND_PHYREXIAN);
        let out = super::super::compare(&rec).unwrap_or_else(|_| panic!("not compared"));
        assert_eq!(out.by_kind.get("hybrid halves offered"), Some(&1));
        assert_eq!(mismatches(&rec), [""; 0]);
        let r = open(&rec, &[&["{W}", "{U/P}"]]);
        assert_eq!(mismatches(&r), field);
    }

    /// The engine's default must leave the least to pay, a Phyrexian symbol counted as one
    /// mana however it's paid: neither a mana more nor a Phyrexian symbol more goes unseen, and
    /// {R} is as good as {W/P}.
    #[test]
    fn a_default_total_that_isnt_the_cheapest_is_reported() {
        let field = ["total cost: order of reductions"];
        let open = |rec: &serde_json::Value, symbols: &[&str]| {
            let mut r = rec.clone();
            r["engine"]["total_open"]["symbols"] = json!(symbols);
            r
        };
        let rec = record(HYBRID_AND_PHYREXIAN_REDUCED);
        let out = super::super::compare(&rec).unwrap_or_else(|_| panic!("not compared"));
        assert_eq!(out.by_kind.get("order of reductions"), Some(&1));
        assert_eq!(mismatches(&rec), [""; 0]);
        for cheapest in [["{R}"], ["{W/P}"]] {
            assert_eq!(mismatches(&open(&rec, &cheapest)), [""; 0], "{cheapest:?}");
        }
        for dearer in [["{R}", "{W}"], ["{R}", "{W/P}"], ["{W/P}", "{W/P}"]] {
            assert_eq!(mismatches(&open(&rec, &dearer)), field, "{dearer:?}");
        }
        // A minimum total cost raises the mana left.
        let mut r = open(&rec, &["{W/P}"]);
        r["minimum"] = json!(3);
        let reported = mismatches(&r);
        assert!(!reported.iter().any(|f| f == field[0]), "{reported:?}");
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
