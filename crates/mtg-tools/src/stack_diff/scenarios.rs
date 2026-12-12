//! (b) Scenarios: the reference's own test inputs (`crates/mtg-stack-ref/tests`), rebuilt in
//! the engine with the real cards they model and played with `TestGame`; every record is
//! compared.

use super::{Opts, Tally};
use mtg_engine::decision::Answer;
use mtg_engine::mana::ManaType;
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

fn main_phase(t: &mut TestGame, p: PlayerId) {
    t.set_step(p, Step::PrecombatMain);
}

/// Three mana of each type in `p`'s pool.
fn lots(t: &mut TestGame, p: PlayerId) {
    for ty in [
        ManaType::W,
        ManaType::U,
        ManaType::B,
        ManaType::R,
        ManaType::G,
        ManaType::C,
    ] {
        t.g.players[p.idx()].mana_pool.add_type(ty, 3);
    }
}

/// `p` casts `name` from their hand with these answers to the target decisions (one list per
/// instance of "target").
fn cast(t: &mut TestGame, p: PlayerId, name: &str, targets: &[&[Entity]]) -> Option<ObjectId> {
    lots(t, p);
    let c = t.hand(p, name);
    for ts in targets {
        t.answer_targets(p, ts);
    }
    t.g.turn.priority = Some(p);
    let r = t.g.cast_spell(p, c, mtg_engine::object::CastMethod::Normal);
    t.g.flush_events();
    r.ok()
}

fn cast_modes(
    t: &mut TestGame,
    p: PlayerId,
    name: &str,
    modes: &[usize],
    targets: &[&[Entity]],
) -> Option<ObjectId> {
    t.answer(p, DecisionKind::Modes, Answer::Indices(modes.to_vec()));
    cast(t, p, name, targets)
}

fn cast_divided(
    t: &mut TestGame,
    p: PlayerId,
    name: &str,
    targets: &[&[Entity]],
    division: &[i64],
) -> Option<ObjectId> {
    t.answer(p, DecisionKind::Divide, Answer::Numbers(division.to_vec()));
    cast(t, p, name, targets)
}

fn cast_x(
    t: &mut TestGame,
    p: PlayerId,
    name: &str,
    x: i64,
    targets: &[&[Entity]],
) -> Option<ObjectId> {
    t.answer(p, DecisionKind::X, Answer::Number(x));
    cast(t, p, name, targets)
}

fn kill(t: &mut TestGame, p: PlayerId, victim: ObjectId) {
    cast(t, p, "Murder", &[&[o(victim)]]);
}

/// The scenarios: (label, builder). Each sets up a board, casts or activates, and resolves.
pub fn scenarios() -> Vec<(&'static str, Build)> {
    vec![
        // announce.rs
        (
            "Shock: any target among creatures, players, planeswalkers, battles",
            |t| {
                main_phase(t, P0);
                t.battlefield(P1, "Grizzly Bears");
                t.battlefield(P1, "Mind Stone");
                t.battlefield(P1, "Forest");
                t.battlefield(P1, "Jace Beleren");
                cast(t, P0, "Shock", &[&[pl(P1)]]);
                t.resolve_all();
            },
        ),
        ("Cancel can't target itself", |t| {
            main_phase(t, P1);
            let s = cast(t, P1, "Shock", &[&[pl(P0)]]).unwrap();
            cast(t, P0, "Cancel", &[&[o(s)]]);
            t.resolve_all();
        }),
        ("Decimate an artifact creature twice", |t| {
            main_phase(t, P0);
            let orn = t.battlefield(P1, "Ornithopter");
            let ench = t.battlefield(P1, "Pacifism");
            let land = t.battlefield(P1, "Forest");
            cast(
                t,
                P0,
                "Decimate",
                &[&[o(orn)], &[o(orn)], &[o(ench)], &[o(land)]],
            );
            t.resolve_all();
        }),
        ("Decimate without an enchantment", |t| {
            main_phase(t, P0);
            let orn = t.battlefield(P1, "Ornithopter");
            let land = t.battlefield(P1, "Forest");
            cast(t, P0, "Decimate", &[&[o(orn)], &[o(orn)], &[], &[o(land)]]);
        }),
        ("Hex needs six creatures", |t| {
            main_phase(t, P0);
            let mut v = Vec::new();
            for _ in 0..6 {
                v.push(o(t.battlefield(P1, "Grizzly Bears")));
            }
            cast(t, P0, "Hex", &[&v]);
            t.resolve_all();
        }),
        ("Hex with five creatures", |t| {
            main_phase(t, P0);
            let mut v = Vec::new();
            for _ in 0..5 {
                v.push(o(t.battlefield(P1, "Grizzly Bears")));
            }
            cast(t, P0, "Hex", &[&v]);
        }),
        ("Seeds of Strength on one creature three times", |t| {
            main_phase(t, P0);
            let b = t.battlefield(P0, "Grizzly Bears");
            cast(t, P0, "Seeds of Strength", &[&[o(b)], &[o(b)], &[o(b)]]);
            t.resolve_all();
        }),
        ("Arc Trail: another target", |t| {
            main_phase(t, P0);
            let b = t.battlefield(P1, "Grizzly Bears");
            cast(t, P0, "Arc Trail", &[&[o(b)], &[pl(P1)]]);
            t.resolve_all();
        }),
        ("Orim's Thunder unkicked", |t| {
            main_phase(t, P0);
            let m = t.battlefield(P1, "Mind Stone");
            t.battlefield(P1, "Grizzly Bears");
            t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(false));
            cast(t, P0, "Orim's Thunder", &[&[o(m)]]);
            t.resolve_all();
        }),
        ("Orim's Thunder kicked", |t| {
            main_phase(t, P0);
            let m = t.battlefield(P1, "Mind Stone");
            let b = t.battlefield(P1, "Grizzly Bears");
            t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(true));
            cast(t, P0, "Orim's Thunder", &[&[o(m)], &[o(b)]]);
            t.resolve_all();
        }),
        ("Rushing River kicked", |t| {
            main_phase(t, P0);
            let m = t.battlefield(P1, "Mind Stone");
            let b = t.battlefield(P1, "Grizzly Bears");
            t.battlefield(P0, "Forest");
            t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(true));
            cast(t, P0, "Rushing River", &[&[o(m)], &[o(b)]]);
            t.resolve_all();
        }),
        ("Electrolyze divided between two targets", |t| {
            main_phase(t, P0);
            let b = t.battlefield(P1, "Grizzly Bears");
            cast_divided(t, P0, "Electrolyze", &[&[o(b), pl(P1)]], &[1, 1]);
            t.resolve_all();
        }),
        ("Arc Lightning among three targets", |t| {
            main_phase(t, P0);
            let b = t.battlefield(P1, "Grizzly Bears");
            let e = t.battlefield(P1, "Llanowar Elves");
            cast_divided(t, P0, "Arc Lightning", &[&[o(b), o(e), pl(P1)]], &[1, 1, 1]);
            t.resolve_all();
        }),
        ("Fire Covenant with X = 0", |t| {
            main_phase(t, P0);
            t.battlefield(P1, "Grizzly Bears");
            cast_x(t, P0, "Fire Covenant", 0, &[&[]]);
            t.resolve_all();
        }),
        ("Fire Covenant with X = 4", |t| {
            main_phase(t, P0);
            let b = t.battlefield(P1, "Grizzly Bears");
            let e = t.battlefield(P1, "Llanowar Elves");
            cast_x(t, P0, "Fire Covenant", 4, &[&[o(b), o(e)]]);
            t.resolve_all();
        }),
        ("Fiery Justice", |t| {
            main_phase(t, P0);
            let b = t.battlefield(P1, "Grizzly Bears");
            cast_divided(
                t,
                P0,
                "Fiery Justice",
                &[&[o(b), pl(P1)], &[pl(P1)]],
                &[3, 2],
            );
            t.resolve_all();
        }),
        ("Leyline of Sanctity stops the opponent only", |t| {
            main_phase(t, P0);
            t.battlefield(P1, "Leyline of Sanctity");
            t.battlefield(P0, "Leyline of Sanctity");
            cast(t, P0, "Shock", &[&[pl(P0)]]);
            t.resolve_all();
        }),
        ("Hexproof, shroud, protection and bans", |t| {
            main_phase(t, P0);
            t.battlefield(P1, "Gladecover Scout");
            t.battlefield(P1, "Simic Sky Swallower");
            t.battlefield(P1, "Paladin en-Vec");
            t.battlefield(P1, "Karplusan Strider");
            t.battlefield(P0, "Gladecover Scout");
            t.battlefield(P0, "Karplusan Strider");
            let b = t.battlefield(P1, "Grizzly Bears");
            cast(t, P0, "Lightning Bolt", &[&[o(b)]]);
            cast(t, P0, "Doom Blade", &[&[o(b)]]);
            cast(t, P0, "Snap", &[&[o(b)]]);
            t.resolve_all();
        }),
        ("Knight of Grace: hexproof from black", |t| {
            main_phase(t, P0);
            t.battlefield(P1, "Knight of Grace");
            t.battlefield(P0, "Knight of Grace");
            let b = t.battlefield(P1, "Grizzly Bears");
            cast(t, P0, "Doom Blade", &[&[o(b)]]);
            cast(t, P0, "Swords to Plowshares", &[&[o(b)]]);
            t.resolve_all();
        }),
        ("Ward triggers", |t| {
            main_phase(t, P0);
            let w = t.battlefield(P1, "Waterfall Aerialist");
            cast(t, P0, "Lightning Bolt", &[&[o(w)]]);
            t.resolve_all();
        }),
        ("Tectonic Giant targeted twice", |t| {
            main_phase(t, P0);
            let g = t.battlefield(P1, "Tectonic Giant");
            cast(t, P0, "Seeds of Strength", &[&[o(g)], &[o(g)], &[o(g)]]);
            t.resolve_all();
        }),
        ("Abzan Charm's exile mode", |t| {
            main_phase(t, P0);
            let g = t.battlefield(P1, "Simic Sky Swallower");
            let b = t.battlefield(P1, "Hill Giant");
            let _ = g;
            cast_modes(t, P0, "Abzan Charm", &[0], &[&[o(b)]]);
            t.resolve_all();
        }),
        ("Abzan Charm's counters mode", |t| {
            main_phase(t, P0);
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Llanowar Elves");
            cast_modes(t, P0, "Abzan Charm", &[2], &[&[o(a), o(b)]]);
            t.answer(P0, DecisionKind::Divide, Answer::Numbers(vec![1, 1]));
            t.resolve_all();
        }),
        ("Cryptic Command: counter and bounce", |t| {
            main_phase(t, P1);
            let s = cast(t, P1, "Shock", &[&[pl(P0)]]).unwrap();
            let b = t.battlefield(P1, "Grizzly Bears");
            cast_modes(t, P0, "Cryptic Command", &[0, 1], &[&[o(s)], &[o(b)]]);
            t.resolve_all();
        }),
        ("Branching Bolt: both modes", |t| {
            main_phase(t, P0);
            let f = t.battlefield(P1, "Serra Angel");
            let b = t.battlefield(P1, "Grizzly Bears");
            cast_modes(t, P0, "Branching Bolt", &[0, 1], &[&[o(f)], &[o(b)]]);
            t.resolve_all();
        }),
        ("Branching Bolt without a flier", |t| {
            main_phase(t, P0);
            let b = t.battlefield(P1, "Grizzly Bears");
            cast_modes(t, P0, "Branching Bolt", &[1], &[&[o(b)]]);
            t.resolve_all();
        }),
        ("Blatant Thievery", |t| {
            main_phase(t, P0);
            let b = t.battlefield(P1, "Grizzly Bears");
            cast(t, P0, "Blatant Thievery", &[&[o(b)]]);
            t.resolve_all();
        }),
        ("Shifting Loyalties", |t| {
            main_phase(t, P0);
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P1, "Hill Giant");
            cast(t, P0, "Shifting Loyalties", &[&[o(a), o(b)]]);
            t.resolve_all();
        }),
        ("Shifting Loyalties: no shared type", |t| {
            main_phase(t, P0);
            let a = t.battlefield(P0, "Mind Stone");
            let b = t.battlefield(P1, "Hill Giant");
            cast(t, P0, "Shifting Loyalties", &[&[o(a), o(b)]]);
        }),
        ("Chaos Mutation", |t| {
            main_phase(t, P0);
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P1, "Hill Giant");
            cast(t, P0, "Chaos Mutation", &[&[o(a), o(b)]]);
            t.resolve_all();
        }),
        ("Horses of the Bruinen: up to two", |t| {
            main_phase(t, P1);
            let s = cast(t, P1, "Shock", &[&[pl(P0)]]).unwrap();
            cast(t, P0, "Horses of the Bruinen", &[&[o(s)]]);
            t.resolve_all();
        }),
        ("Regenesis: up to two cards in your graveyard", |t| {
            main_phase(t, P0);
            let a = t.graveyard(P0, "Grizzly Bears");
            t.graveyard(P1, "Hill Giant");
            cast(t, P0, "Regenesis", &[&[o(a)]]);
            t.resolve_all();
        }),
        ("Deflection: a spell with a single target", |t| {
            main_phase(t, P1);
            let b = t.battlefield(P0, "Grizzly Bears");
            let g = t.battlefield(P1, "Hill Giant");
            let s = cast(t, P1, "Lightning Bolt", &[&[o(b)]]).unwrap();
            cast(t, P0, "Deflection", &[&[o(s)]]);
            t.answer_targets(P0, &[o(g)]);
            t.resolve_all();
        }),
        ("Deflection without another legal target", |t| {
            main_phase(t, P1);
            let b = t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Vampire Nighthawk");
            let s = cast(t, P1, "Doom Blade", &[&[o(b)]]).unwrap();
            cast(t, P0, "Deflection", &[&[o(s)]]);
            t.resolve_all();
        }),
        ("Misdirection on a counterspell", |t| {
            main_phase(t, P1);
            let a = cast(t, P1, "Shock", &[&[pl(P0)]]).unwrap();
            let b = cast(t, P1, "Lightning Bolt", &[&[pl(P0)]]).unwrap();
            let c = cast(t, P0, "Cancel", &[&[o(a)]]).unwrap();
            cast(t, P1, "Misdirection", &[&[o(c)]]);
            t.answer_targets(P1, &[o(b)]);
            t.resolve_all();
        }),
        // change.rs
        ("Redirect swaps Arc Trail's targets", |t| {
            main_phase(t, P1);
            let bear = t.battlefield(P0, "Runeclaw Bear");
            let elves = t.battlefield(P0, "Llanowar Elves");
            let s = cast(t, P1, "Arc Trail", &[&[o(bear)], &[o(elves)]]).unwrap();
            cast(t, P0, "Redirect", &[&[o(s)]]);
            t.answer_targets(P0, &[o(elves)]);
            t.answer_targets(P0, &[o(bear)]);
            t.resolve_all();
        }),
        ("Redirect into an illegal final set", |t| {
            main_phase(t, P1);
            let bear = t.battlefield(P0, "Runeclaw Bear");
            let elves = t.battlefield(P0, "Llanowar Elves");
            let s = cast(t, P1, "Arc Trail", &[&[o(bear)], &[o(elves)]]).unwrap();
            cast(t, P0, "Redirect", &[&[o(s)]]);
            t.answer_targets(P0, &[o(elves)]);
            t.answer_targets(P0, &[]);
            t.resolve_all();
        }),
        ("Redirect keeps an illegal target", |t| {
            main_phase(t, P1);
            let bear = t.battlefield(P0, "Grizzly Bears");
            let s = cast(t, P1, "Sorin's Thirst", &[&[o(bear)]]).unwrap();
            cast(t, P0, "Redirect", &[&[o(s)]]);
            kill(t, P0, bear);
            t.resolve();
            t.resolve_all();
        }),
        ("Redirect a Pacifism spell", |t| {
            main_phase(t, P1);
            let bear = t.battlefield(P0, "Grizzly Bears");
            let elves = t.battlefield(P1, "Llanowar Elves");
            let s = cast(t, P1, "Pacifism", &[&[o(bear)]]).unwrap();
            cast(t, P0, "Redirect", &[&[o(s)]]);
            t.answer_targets(P0, &[o(elves)]);
            t.resolve_all();
        }),
        ("Willbender must change the target", |t| {
            main_phase(t, P1);
            let bear = t.battlefield(P0, "Grizzly Bears");
            let w = t.battlefield(P0, "Willbender");
            t.battlefield(P1, "Hill Giant");
            let _ = w;
            let s = cast(t, P1, "Lightning Bolt", &[&[o(bear)]]).unwrap();
            let _ = s;
            t.resolve_all();
        }),
        ("Bolt Bend", |t| {
            main_phase(t, P1);
            let bear = t.battlefield(P0, "Grizzly Bears");
            let giant = t.battlefield(P1, "Hill Giant");
            t.battlefield(P0, "Hill Giant");
            let s = cast(t, P1, "Lightning Bolt", &[&[o(bear)]]).unwrap();
            cast(t, P0, "Bolt Bend", &[&[o(s)]]);
            t.answer_targets(P0, &[o(giant)]);
            t.resolve_all();
        }),
        ("Spellskite changes a target to itself", |t| {
            main_phase(t, P1);
            let skite = t.battlefield(P0, "Spellskite");
            let bear = t.battlefield(P0, "Grizzly Bears");
            let s = cast(t, P1, "Lightning Bolt", &[&[o(bear)]]).unwrap();
            lots(t, P0);
            let _ = t.activate(P0, skite, 0, &[o(s)]);
            t.resolve_all();
        }),
        (
            "Spellskite can't be the target of Doom Blade's controller's choice",
            |t| {
                main_phase(t, P1);
                let skite = t.battlefield(P0, "Spellskite");
                let bear = t.battlefield(P0, "Grizzly Bears");
                let s = cast(t, P1, "Shock", &[&[pl(P0)]]).unwrap();
                let _ = bear;
                lots(t, P0);
                let _ = t.activate(P0, skite, 0, &[o(s)]);
                t.resolve_all();
            },
        ),
        // copy.rs
        ("Twincast an Electrolyze", |t| {
            main_phase(t, P1);
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Llanowar Elves");
            let s = cast_divided(t, P1, "Electrolyze", &[&[o(a), pl(P0)]], &[1, 1]).unwrap();
            cast(t, P0, "Twincast", &[&[o(s)]]);
            t.answer_yes(P0, true);
            t.answer_targets(P0, &[o(b)]);
            t.answer_targets(P0, &[pl(P1)]);
            t.resolve_all();
        }),
        ("Fork an Emerald Charm", |t| {
            main_phase(t, P1);
            let a = t.battlefield(P1, "Pacifism");
            let s = cast_modes(t, P1, "Emerald Charm", &[2], &[&[o(a)]]);
            if let Some(s) = s {
                cast(t, P0, "Fork", &[&[o(s)]]);
            }
            t.answer_yes(P0, false);
            t.resolve_all();
        }),
        (
            "Reverberate a Lightning Bolt aimed at a ward creature",
            |t| {
                main_phase(t, P1);
                let w = t.battlefield(P0, "Waterfall Aerialist");
                let s = cast(t, P1, "Lightning Bolt", &[&[pl(P0)]]).unwrap();
                cast(t, P0, "Reverberate", &[&[o(s)]]);
                t.answer_yes(P0, true);
                t.answer_targets(P0, &[o(w)]);
                t.resolve_all();
            },
        ),
        (
            "Beamsplitter Mage copies a spell that targets only it",
            |t| {
                main_phase(t, P0);
                let m = t.battlefield(P0, "Beamsplitter Mage");
                t.battlefield(P0, "Grizzly Bears");
                t.battlefield(P1, "Gladecover Scout");
                cast(t, P0, "Giant Growth", &[&[o(m)]]);
                t.resolve_all();
            },
        ),
        // resolve.rs
        ("Sorin's Thirst with an illegal target", |t| {
            main_phase(t, P1);
            let b = t.battlefield(P0, "Grizzly Bears");
            cast(t, P1, "Sorin's Thirst", &[&[o(b)]]);
            kill(t, P0, b);
            t.resolve_all();
        }),
        (
            "Plague Spores with one permanent illegal for one instance",
            |t| {
                main_phase(t, P0);
                let c = t.battlefield(P1, "Dryad Arbor");
                let l = t.battlefield(P1, "Forest");
                cast(t, P0, "Plague Spores", &[&[o(c)], &[o(l)]]);
                t.resolve_all();
            },
        ),
        ("Electrolyze partly illegal", |t| {
            main_phase(t, P1);
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Llanowar Elves");
            cast_divided(t, P1, "Electrolyze", &[&[o(a), o(b)]], &[1, 1]);
            kill(t, P0, a);
            t.resolve_all();
        }),
        ("Fireball divided among the legal targets", |t| {
            main_phase(t, P0);
            let a = t.battlefield(P1, "Grizzly Bears");
            let b = t.battlefield(P1, "Llanowar Elves");
            cast_x(t, P0, "Fireball", 4, &[&[o(a), o(b)]]);
            kill(t, P0, a);
            t.resolve_all();
        }),
        ("Swords to Plowshares", |t| {
            main_phase(t, P0);
            let a = t.battlefield(P1, "Grizzly Bears");
            cast(t, P0, "Swords to Plowshares", &[&[o(a)]]);
            t.resolve_all();
        }),
        ("Pacifism with an illegal target", |t| {
            main_phase(t, P1);
            let b = t.battlefield(P0, "Grizzly Bears");
            cast(t, P1, "Pacifism", &[&[o(b)]]);
            kill(t, P0, b);
            t.resolve_all();
        }),
        ("Curse of the Pierced Heart", |t| {
            main_phase(t, P0);
            cast(t, P0, "Curse of the Pierced Heart", &[&[pl(P1)]]);
            t.resolve_all();
        }),
        ("Prodigal Pyromancer's ability after it left", |t| {
            main_phase(t, P0);
            let p = t.battlefield(P0, "Prodigal Pyromancer");
            let _ = t.activate(P0, p, 0, &[pl(P1)]);
            kill(t, P1, p);
            t.resolve_all();
        }),
        ("Knight of Autumn's modal trigger", |t| {
            main_phase(t, P0);
            let a = t.battlefield(P1, "Pacifism");
            t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![1]));
            t.answer_targets(P0, &[o(a)]);
            cast(t, P0, "Knight of Autumn", &[]);
            t.resolve_all();
        }),
        ("Knight of Autumn without artifacts or enchantments", |t| {
            main_phase(t, P0);
            t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![1]));
            cast(t, P0, "Knight of Autumn", &[]);
            t.resolve_all();
        }),
        ("Fling", |t| {
            main_phase(t, P0);
            let b = t.battlefield(P0, "Hill Giant");
            t.answer_choose(P0, &[o(b)]);
            cast(t, P0, "Fling", &[&[pl(P1)]]);
            t.resolve_all();
        }),
        ("Dismantling Wave", |t| {
            main_phase(t, P0);
            let a = t.battlefield(P1, "Mind Stone");
            cast_x(t, P0, "Dismantling Wave", 0, &[&[o(a)]]);
            t.resolve_all();
        }),
        ("Comet Storm kicked once", |t| {
            main_phase(t, P0);
            let a = t.battlefield(P1, "Grizzly Bears");
            t.answer(P0, DecisionKind::Number, Answer::Number(1));
            cast_x(t, P0, "Comet Storm", 1, &[&[o(a), pl(P1)]]);
            t.resolve_all();
        }),
        ("Moment of Triumph", |t| {
            main_phase(t, P0);
            let a = t.battlefield(P0, "Grizzly Bears");
            cast(t, P0, "Moment of Triumph", &[&[o(a)]]);
            t.resolve_all();
        }),
        // Readings and the disagreements of the nversion-stack-2 report.
        (
            "Chaos Mutation: one target gone, the other now under its last controller",
            |t| {
                // Reading 1 against `dependent-target-checked-against-an-illegal-target`.
                main_phase(t, P0);
                let a = t.battlefield(P0, "Grizzly Bears");
                let b = t.battlefield(P1, "Hill Giant");
                cast(t, P0, "Chaos Mutation", &[&[o(a), o(b)]]);
                cast(t, P1, "Murder", &[&[o(a)]]);
                cast(t, P1, "Ray of Command", &[&[o(a)]]);
                t.resolve_all();
            },
        ),
        ("Meteor Swarm with X greater than 8", |t| {
            main_phase(t, P0);
            let mut v = Vec::new();
            for _ in 0..9 {
                v.push(o(t.battlefield(P1, "Grizzly Bears")));
            }
            cast_x(t, P0, "Meteor Swarm", 9, &[&v]);
        }),
        ("Meteor Swarm divided among eight", |t| {
            main_phase(t, P0);
            let mut v = Vec::new();
            for _ in 0..8 {
                v.push(o(t.battlefield(P1, "Grizzly Bears")));
            }
            t.answer(P0, DecisionKind::Divide, Answer::Numbers(vec![1; 8]));
            cast_x(t, P0, "Meteor Swarm", 8, &[&v]);
            t.resolve_all();
        }),
        ("Dennick, Pious Apprentice stops Raise Dead", |t| {
            main_phase(t, P0);
            t.battlefield(P1, "Dennick, Pious Apprentice");
            let a = t.graveyard(P0, "Grizzly Bears");
            cast(t, P0, "Raise Dead", &[&[o(a)]]);
        }),
        ("Ravager Wurm: choose neither mode", |t| {
            main_phase(t, P0);
            t.battlefield(P1, "Grizzly Bears");
            t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![]));
            cast(t, P0, "Ravager Wurm", &[]);
            t.resolve_all();
        }),
        ("Sawblade Slinger with no mode it could choose", |t| {
            main_phase(t, P0);
            cast(t, P0, "Sawblade Slinger", &[]);
            t.resolve_all();
        }),
        (
            "Gilded Drake: still resolves if its target becomes illegal",
            |t| {
                main_phase(t, P0);
                let b = t.battlefield(P1, "Grizzly Bears");
                t.answer_targets(P0, &[o(b)]);
                cast(t, P0, "Gilded Drake", &[]);
                t.settle();
                kill(t, P1, b);
                t.resolve_all();
            },
        ),
        (
            "Fork's red copy can't target a creature with protection from red",
            |t| {
                // Reading 11.
                main_phase(t, P1);
                let a = t.battlefield(P1, "Grizzly Bears");
                let pal = t.battlefield(P0, "Paladin en-Vec");
                let s = cast(t, P1, "Giant Growth", &[&[o(a)]]).unwrap();
                cast(t, P0, "Fork", &[&[o(s)]]);
                t.answer_yes(P0, true);
                t.answer_targets(P0, &[o(pal)]);
                t.resolve_all();
            },
        ),
        (
            "Twincast a Blatant Thievery: the copy keeps the bound player",
            |t| {
                // Reading 22.
                main_phase(t, P0);
                let a = t.battlefield(P1, "Grizzly Bears");
                let h = t.battlefield(P1, "Hill Giant");
                let s = cast(t, P0, "Blatant Thievery", &[&[o(a)]]).unwrap();
                cast(t, P1, "Twincast", &[&[o(s)]]);
                t.answer_yes(P1, true);
                t.answer_targets(P1, &[o(h)]);
                t.resolve_all();
            },
        ),
        ("Twincast keeps an unchanged target that ward sees", |t| {
            // Reading 4.
            main_phase(t, P0);
            let w = t.battlefield(P1, "Waterfall Aerialist");
            let s = cast(t, P0, "Lightning Bolt", &[&[o(w)]]).unwrap();
            cast(t, P0, "Twincast", &[&[o(s)]]);
            t.answer_yes(P0, false);
            t.resolve_all();
        }),
        ("Redirect Arc Trail's first target onto its second", |t| {
            // Readings 3 and 7: the final set must stay legal.
            main_phase(t, P1);
            let bear = t.battlefield(P0, "Runeclaw Bear");
            let elves = t.battlefield(P0, "Llanowar Elves");
            let s = cast(t, P1, "Arc Trail", &[&[o(bear)], &[o(elves)]]).unwrap();
            cast(t, P0, "Redirect", &[&[o(s)]]);
            t.answer_yes(P0, true);
            t.answer_targets(P0, &[]);
            t.answer_targets(P0, &[o(bear)]);
            t.resolve_all();
        }),
        ("Fiery Justice with no damage targets", |t| {
            // Reading 2.
            main_phase(t, P0);
            t.battlefield(P1, "Grizzly Bears");
            cast(t, P0, "Fiery Justice", &[&[], &[pl(P1)]]);
            t.resolve_all();
        }),
        ("Fire Covenant with X = 3 and no targets", |t| {
            // Reading 2.
            main_phase(t, P0);
            t.battlefield(P1, "Grizzly Bears");
            cast_x(t, P0, "Fire Covenant", 3, &[&[]]);
            t.resolve_all();
        }),
        ("Shifting Loyalties: same controller", |t| {
            // Reading 15.
            main_phase(t, P0);
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Hill Giant");
            cast(t, P0, "Shifting Loyalties", &[&[o(a), o(b)]]);
            t.resolve_all();
        }),
        ("Hexproof gained by a control change after targeting", |t| {
            // Reading 10.
            main_phase(t, P1);
            let g = t.battlefield(P0, "Gladecover Scout");
            let _ = g;
            let b = t.battlefield(P0, "Grizzly Bears");
            cast(t, P1, "Lightning Bolt", &[&[o(b)]]);
            cast(t, P0, "Ranger's Guile", &[&[o(b)]]);
            t.resolve_all();
        }),
        ("Psionic Blast", |t| {
            main_phase(t, P0);
            cast(t, P0, "Psionic Blast", &[&[pl(P1)]]);
            t.resolve_all();
        }),
    ]
}

/// The records of the scenario labelled `label`.
#[cfg(test)]
pub fn records_of(label: &str) -> Vec<serde_json::Value> {
    let (_, build) = scenarios()
        .into_iter()
        .find(|(l, _)| *l == label)
        .expect("no such scenario");
    mtg_engine::stack_export::start();
    let mut t = TestGame::new(2);
    build(&mut t);
    drop(t);
    mtg_engine::stack_export::finish()
}

/// Runs every scenario.
#[cfg(test)]
pub fn run(opts: &Opts) -> Tally {
    run_writing(opts, None)
}

/// Runs every scenario; with `write`, also writes every record (one JSON line each) there.
pub fn run_writing(opts: &Opts, write: Option<&str>) -> Tally {
    let mut lines = String::new();
    let mut total = Tally::default();
    for (label, build) in scenarios() {
        mtg_engine::stack_export::start();
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut t = TestGame::new(2);
            build(&mut t);
        }));
        let records = mtg_engine::stack_export::finish();
        if r.is_err() {
            total.error(&format!("scenario panicked: {label}"));
            continue;
        }
        if records.is_empty() {
            total.error(&format!("scenario recorded nothing: {label}"));
        }
        for (k, rec) in records.iter().enumerate() {
            let l = format!("{label} #{k}");
            if write.is_some() {
                lines.push_str(&serde_json::json!({"label": l, "record": rec}).to_string());
                lines.push('\n');
            }
            total.record(&l, rec, opts);
        }
    }
    if let Some(f) = write {
        let _ = std::fs::write(f, lines);
    }
    total
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every scenario is recorded and the engine agrees with the reference on it, except
    /// where a registered reading explains the difference (the nversion-stack-2 report).
    /// The reference bugs found (a trigger with no mode chosen, more targets than a divided
    /// amount, Dennick's ban on cards in graveyards) were fixed in the reference: their
    /// scenarios must agree.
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
        assert_eq!(t.disagreed, 0, "{:?}", t.groups.keys().collect::<Vec<_>>());
        assert!(
            t.skipped.keys().all(|k| k == "announce: no target slots"),
            "{:?}",
            t.skipped
        );
        assert!(t.total_compared() >= scenarios().len());
        assert_eq!(
            t.readings
                .iter()
                .map(|(k, v)| (k.as_str(), *v))
                .collect::<Vec<_>>(),
            vec![(super::super::known::READING_LKI_RELATION, 1)]
        );
        // No mode chosen for a "choose up to one" trigger, compared as such (CR 700.2b):
        // Ravager Wurm's controller chose neither mode, Sawblade Slinger's had none to choose.
        assert_eq!(t.checks.get("no mode chosen"), Some(&2), "{:?}", t.checks);
    }
}
