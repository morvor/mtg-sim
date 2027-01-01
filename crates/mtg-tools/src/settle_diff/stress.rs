//! (d) Stress boards: the boards of the reference's own tests (`crates/mtg-settle-ref/tests`)
//! recreated in the engine with real cards. Each board is built in a `TestGame`, the engine
//! settles it with the recording on, and every settle loop is compared.

use super::{Opts, Tally};
use mtg_engine::game::GameConfig;
use mtg_engine::testing::*;
use mtg_engine::types::*;
use serde_json::Value as J;
use std::sync::{Arc, Mutex};

type Build = fn(&mut TestGame);

fn damage(t: &mut TestGame, id: ObjectId, n: u32) {
    t.g.objects[id.0 as usize].damage = n;
    t.g.dirty = true;
}

fn deathtouch(t: &mut TestGame, id: ObjectId) {
    t.g.objects[id.0 as usize].damage = 1;
    t.g.objects[id.0 as usize].deathtouch_damage = true;
}

fn counters(t: &mut TestGame, id: ObjectId, kind: &str, n: u32) {
    t.g.objects[id.0 as usize].counters.insert(kind.into(), n);
    t.g.dirty = true;
}

fn attach(t: &mut TestGame, what: ObjectId, to: Entity) {
    t.g.objects[what.0 as usize].attached_to = Some(to);
    t.g.dirty = true;
}

fn life(t: &mut TestGame, p: PlayerId, n: i32) {
    t.g.players[p.0 as usize].life = n;
}

type Board = (&'static str, usize, fn() -> GameConfig, Build);

fn two_headed() -> GameConfig {
    GameConfig::two_headed_giant(vec![0, 1, 0, 1])
}

/// Free-for-All with a range of influence of 1 (CR 801).
fn ranged() -> GameConfig {
    GameConfig {
        range_of_influence: Some(1),
        ..GameConfig::free_for_all()
    }
}

/// Emperor, two teams of three (CR 809).
fn emperor() -> GameConfig {
    GameConfig::emperor(vec![0, 0, 0, 1, 1, 1])
}

/// `source` dealt damage to `to` this turn.
fn dealt_damage(t: &mut TestGame, source: ObjectId, to: ObjectId) {
    t.g.history.damage_by_source.insert((source, to));
}

/// P1's Banisher Priest holding P0's Llanowar Elves, which come back as it leaves (CR 610.3).
fn priest_with_elves(t: &mut TestGame) -> ObjectId {
    let elves = t.battlefield(P0, "Llanowar Elves");
    t.answer_targets(P1, &[Entity::Object(elves)]);
    let priest = t.enter(P1, "Banisher Priest");
    t.resolve_all();
    assert!(!t.on_battlefield(elves));
    priest
}

/// The boards: (label, players, config, builder).
pub fn boards() -> Vec<Board> {
    let std2: fn() -> GameConfig = GameConfig::default;
    let ffa: fn() -> GameConfig = GameConfig::free_for_all;
    vec![
        ("704.5a: zero life", 2, std2, |t| {
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Blood Artist");
            life(t, P1, 0);
        }),
        ("704.5b: drew from an empty library", 2, std2, |t| {
            t.g.players[1].drew_from_empty_library = true;
        }),
        ("704.5c: ten poison counters", 2, std2, |t| {
            t.g.players[1].counters.insert("poison".into(), 10);
        }),
        (
            "704.5g then 704.5d: a token destroyed, then it ceases",
            2,
            std2,
            |t| {
                let tok = t.battlefield(P0, "Grizzly Bears");
                t.g.objects[tok.0 as usize].kind = mtg_engine::object::ObjKind::Token;
                damage(t, tok, 2);
            },
        ),
        (
            "704.5f and 704.5q: zero toughness and counters",
            2,
            std2,
            |t| {
                let a = t.battlefield(P0, "Grizzly Bears");
                counters(t, a, "-1/-1", 2);
                let b = t.battlefield(P1, "Grizzly Bears");
                counters(t, b, "-1/-1", 1);
                counters(t, b, "+1/+1", 3);
                let c = t.battlefield(P1, "Darksteel Myr");
                counters(t, c, "-1/-1", 1);
            },
        ),
        (
            "704.5g/h: lethal damage, deathtouch and indestructible",
            2,
            std2,
            |t| {
                let a = t.battlefield(P0, "Grizzly Bears");
                damage(t, a, 3);
                let b = t.battlefield(P1, "Hill Giant");
                deathtouch(t, b);
                let c = t.battlefield(P1, "Darksteel Myr");
                damage(t, c, 5);
                let d = t.battlefield(P0, "Craw Wurm");
                deathtouch(t, d);
                damage(t, d, 6);
            },
        ),
        ("704.5i: planeswalker with no loyalty", 2, std2, |t| {
            let pw = t.battlefield(P0, "Liliana of the Veil");
            counters(t, pw, "loyalty", 0);
        }),
        ("704.5j: legend rule", 2, std2, |t| {
            t.battlefield(P0, "Isamaru, Hound of Konda");
            t.battlefield(P0, "Isamaru, Hound of Konda");
            t.battlefield(P1, "Isamaru, Hound of Konda");
        }),
        ("704.5j: Mirror Gallery", 2, std2, |t| {
            t.battlefield(P0, "Mirror Gallery");
            t.battlefield(P0, "Isamaru, Hound of Konda");
            t.battlefield(P0, "Isamaru, Hound of Konda");
        }),
        ("704.5j: Kokusho and the legend rule", 2, std2, |t| {
            t.battlefield(P0, "Kokusho, the Evening Star");
            t.battlefield(P0, "Kokusho, the Evening Star");
        }),
        ("704.5k: world rule", 2, std2, |t| {
            let a = t.battlefield(P0, "Concordant Crossroads");
            let b = t.battlefield(P1, "Living Plane");
            t.g.objects[a.0 as usize].world_since = Some(1);
            t.g.objects[b.0 as usize].world_since = Some(2);
        }),
        (
            "704.5m: Auras attached to nothing and illegally",
            2,
            std2,
            |t| {
                t.battlefield(P0, "Pacifism");
                let land = t.battlefield(P1, "Forest");
                let p = t.battlefield(P0, "Pacifism");
                attach(t, p, Entity::Object(land));
                let knight = t.battlefield(P1, "White Knight");
                let q = t.battlefield(P0, "Pacifism");
                attach(t, q, Entity::Object(knight));
                let bears = t.battlefield(P1, "Grizzly Bears");
                let r = t.battlefield(P0, "Pacifism");
                attach(t, r, Entity::Object(bears));
            },
        ),
        (
            "704.5n and 704.5p: Equipment and a creature attached",
            2,
            std2,
            |t| {
                let rock = t.battlefield(P0, "Mind Stone");
                let eq = t.battlefield(P0, "Bonesplitter");
                attach(t, eq, Entity::Object(rock));
                let bears = t.battlefield(P0, "Grizzly Bears");
                let other = t.battlefield(P0, "Hill Giant");
                attach(t, bears, Entity::Object(other));
            },
        ),
        (
            "704.5s: a Saga with its final chapter reached",
            2,
            std2,
            |t| {
                let s = t.battlefield(P0, "History of Benalia");
                counters(t, s, "lore", 3);
            },
        ),
        ("704.5v: a Siege with no defense", 2, std2, |t| {
            let b = t.battlefield(P0, "Invasion of Zendikar");
            counters(t, b, "defense", 0);
        }),
        ("Platinum Angel at zero life", 2, std2, |t| {
            t.battlefield(P1, "Platinum Angel");
            life(t, P1, -3);
        }),
        (
            "Platinum Angel dying with its controller at zero life",
            2,
            std2,
            |t| {
                let a = t.battlefield(P1, "Platinum Angel");
                damage(t, a, 4);
                life(t, P1, 0);
            },
        ),
        ("Phyrexian Unlife at zero life", 2, std2, |t| {
            t.battlefield(P1, "Phyrexian Unlife");
            life(t, P1, 0);
        }),
        ("Blood Artist and Zulaport Cutthroat: APNAP", 2, std2, |t| {
            let a = t.battlefield(P0, "Blood Artist");
            t.battlefield(P1, "Zulaport Cutthroat");
            let b = t.battlefield(P0, "Grizzly Bears");
            let c = t.battlefield(P1, "Grizzly Bears");
            damage(t, a, 1);
            damage(t, b, 2);
            damage(t, c, 2);
        }),
        ("Grave Pact", 2, std2, |t| {
            t.battlefield(P0, "Grave Pact");
            let b = t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Hill Giant");
            damage(t, b, 2);
        }),
        ("Teysa Karlov and Blood Artist", 2, std2, |t| {
            t.battlefield(P0, "Teysa Karlov");
            t.battlefield(P0, "Blood Artist");
            let b = t.battlefield(P1, "Grizzly Bears");
            damage(t, b, 2);
        }),
        ("Teysa Karlov dying with another creature", 2, std2, |t| {
            let te = t.battlefield(P0, "Teysa Karlov");
            t.battlefield(P0, "Zulaport Cutthroat");
            let b = t.battlefield(P0, "Grizzly Bears");
            damage(t, te, 4);
            damage(t, b, 2);
        }),
        (
            "Young Wolf: undying from last known information",
            2,
            std2,
            |t| {
                let w = t.battlefield(P0, "Young Wolf");
                counters(t, w, "-1/-1", 1);
                let v = t.battlefield(P0, "Young Wolf");
                counters(t, v, "+1/+1", 1);
                damage(t, v, 2);
            },
        ),
        ("Butcher of Malakir: two dying together", 2, std2, |t| {
            let a = t.battlefield(P0, "Butcher of Malakir");
            let b = t.battlefield(P0, "Butcher of Malakir");
            t.battlefield(P1, "Grizzly Bears");
            t.battlefield(P1, "Hill Giant");
            damage(t, a, 4);
            damage(t, b, 4);
        }),
        ("Dandân with no Island", 2, std2, |t| {
            t.battlefield(P0, "Dandân");
        }),
        (
            "Free-for-All: a player loses with permanents and triggers",
            4,
            ffa,
            |t| {
                t.battlefield(P1, "Grizzly Bears");
                t.battlefield(P1, "Blood Artist");
                t.battlefield(P2, "Blood Artist");
                t.battlefield(P3, "Zulaport Cutthroat");
                life(t, P1, 0);
            },
        ),
        ("Free-for-All: two players lose at once", 4, ffa, |t| {
            t.battlefield(P2, "Blood Artist");
            life(t, P1, 0);
            life(t, P3, -2);
        }),
        ("Two-Headed Giant: team life", 4, two_headed, |t| {
            t.battlefield(P0, "Blood Artist");
            t.battlefield(P1, "Grizzly Bears");
            for p in [1, 3] {
                t.g.players[p].life = 0;
            }
        }),
        ("Lich's Mirror at zero life", 2, std2, |t| {
            t.battlefield(P1, "Lich's Mirror");
            t.battlefield(P1, "Grizzly Bears");
            t.hand(P1, "Hill Giant");
            t.graveyard(P1, "Craw Wurm");
            t.battlefield(P0, "Blood Artist");
            life(t, P1, -2);
        }),
        (
            "Lich's Mirror and a creature dying in the same check",
            2,
            std2,
            |t| {
                t.battlefield(P1, "Lich's Mirror");
                let b = t.battlefield(P1, "Grizzly Bears");
                damage(t, b, 2);
                life(t, P1, 0);
                // Its controller takes the graveyard (Lich's Mirror's ruling), as the reference
                // always does.
                t.answer_yes(P1, false);
            },
        ),
        ("Blood Tyrant sees a player lose", 4, ffa, |t| {
            t.battlefield(P0, "Blood Tyrant");
            t.battlefield(P2, "Sengir, the Dark Baron");
            t.battlefield(P1, "Grizzly Bears");
            life(t, P1, 0);
        }),
        ("Sengir dies with other creatures", 2, std2, |t| {
            let s = t.battlefield(P0, "Sengir, the Dark Baron");
            let b = t.battlefield(P1, "Grizzly Bears");
            damage(t, s, 2);
            damage(t, b, 2);
        }),
        (
            "Historian's Boon and a Saga's final chapter",
            2,
            std2,
            |t| {
                t.battlefield(P0, "Historian's Boon");
                t.battlefield(P1, "Historian's Boon");
                let s = t.battlefield(P0, "History of Benalia");
                counters(t, s, "lore", 2);
                t.g.recompute();
                t.g.add_counters(Entity::Object(s), "lore", 1, None);
            },
        ),
        (
            "Historian's Boon and a final chapter with no legal target (603.3d)",
            2,
            std2,
            |t| {
                // The Eldest Reborn's III targets a creature or planeswalker card in a
                // graveyard: none, so it's removed; it triggered all the same, and so did
                // the Boon (603.3b's second part), before the Saga is sacrificed.
                t.battlefield(P0, "Historian's Boon");
                let s = t.battlefield(P0, "The Eldest Reborn");
                counters(t, s, "lore", 2);
                t.g.recompute();
                t.g.add_counters(Entity::Object(s), "lore", 1, None);
            },
        ),
        (
            "Strict Proctor's ability goes on the stack before ward's (603.3b)",
            2,
            std2,
            |t| {
                t.battlefield(P1, "Strict Proctor");
                let guard = t.battlefield(P1, "Tomakul Honor Guard");
                t.answer_targets(P0, &[Entity::Object(guard)]);
                t.enter(P0, "Man-o'-War");
            },
        ),
        (
            "603.4 with 603.8: Lurking Jackals and Hidden Predators (state triggers with an intervening if)",
            2,
            std2,
            |t| {
                t.battlefield(P0, "Lurking Jackals");
                t.battlefield(P0, "Hidden Predators");
                t.battlefield(P1, "Craw Wurm");
                life(t, P1, 10);
            },
        ),
        (
            "603.2c: \"one or more other creatures you control die\" once for the event",
            2,
            std2,
            |t| {
                t.battlefield(P0, "Vengeful Townsfolk");
                let a = t.battlefield(P0, "Grizzly Bears");
                let b = t.battlefield(P0, "Hill Giant");
                damage(t, a, 2);
                damage(t, b, 3);
            },
        ),
        (
            "Sengir Vampire: a creature dealt damage by it this turn dies",
            2,
            std2,
            |t| {
                let v = t.battlefield(P0, "Sengir Vampire");
                let a = t.battlefield(P1, "Grizzly Bears");
                let b = t.battlefield(P1, "Hill Giant");
                damage(t, a, 2);
                damage(t, b, 3);
                dealt_damage(t, v, a);
            },
        ),
        (
            "Bridge from Below in a graveyard (113.6b) and a creature dying",
            2,
            std2,
            |t| {
                t.graveyard(P0, "Bridge from Below");
                let a = t.battlefield(P0, "Grizzly Bears");
                damage(t, a, 2);
            },
        ),
        (
            "701.19b: Clergy of the Holy Nimbus regenerates itself",
            2,
            std2,
            |t| {
                let c = t.battlefield(P0, "Clergy of the Holy Nimbus");
                damage(t, c, 2);
                let a = t.battlefield(P1, "Grizzly Bears");
                damage(t, a, 2);
            },
        ),
        (
            "603.2d: Drivnod, Carnage Dominus and Blood Artist",
            2,
            std2,
            |t| {
                t.battlefield(P0, "Drivnod, Carnage Dominus");
                t.battlefield(P0, "Blood Artist");
                let a = t.battlefield(P1, "Grizzly Bears");
                damage(t, a, 2);
            },
        ),
        (
            "603.2d with \"triggers only once each turn\": Vraan, Executioner Thane and Teysa Karlov",
            2,
            std2,
            |t| {
                t.battlefield(P0, "Vraan, Executioner Thane");
                t.battlefield(P0, "Teysa Karlov");
                let a = t.battlefield(P0, "Grizzly Bears");
                let b = t.battlefield(P0, "Hill Giant");
                damage(t, a, 2);
                damage(t, b, 3);
            },
        ),
        (
            "701.3d with 702.103f: a bestowed Nyxborn Rollicker whose creature dies",
            2,
            std2,
            |t| {
                let bears = t.battlefield(P0, "Grizzly Bears");
                t.lands(P0, "Mountain", 2);
                let card = t.hand(P0, "Nyxborn Rollicker");
                t.cast(P0, card)
                    .method(mtg_engine::object::CastMethod::Keyword(
                        mtg_engine::keywords::KeywordKind::Bestow,
                    ))
                    .target(bears)
                    .go();
                t.resolve_all();
                damage(t, bears, 3);
            },
        ),
        (
            "701.3d: Grafted Wargear and Pacifism on a creature that dies",
            2,
            std2,
            |t| {
                let bears = t.battlefield(P0, "Grizzly Bears");
                let wargear = t.battlefield(P0, "Grafted Wargear");
                attach(t, wargear, Entity::Object(bears));
                let pacifism = t.battlefield(P1, "Pacifism");
                attach(t, pacifism, Entity::Object(bears));
                damage(t, bears, 4);
            },
        ),
        (
            "603.8 with 704.3: Emperor Crocodile in the state between two checks (Ambush Commander dies, a bestowed Nyxborn Rollicker on a Forest)",
            2,
            std2,
            |t| {
                let commander = t.battlefield(P0, "Ambush Commander");
                let forest = t.battlefield(P0, "Forest");
                t.battlefield(P0, "Emperor Crocodile");
                t.lands(P0, "Mountain", 2);
                let card = t.hand(P0, "Nyxborn Rollicker");
                t.cast(P0, card)
                    .method(mtg_engine::object::CastMethod::Keyword(
                        mtg_engine::keywords::KeywordKind::Bestow,
                    ))
                    .target(forest)
                    .go();
                t.resolve_all();
                damage(t, commander, 2);
            },
        ),
        (
            "603.8 with 610.3: Porphyry Nodes in the state before the last creature's return",
            2,
            std2,
            |t| {
                let priest = priest_with_elves(t);
                t.battlefield(P0, "Porphyry Nodes");
                damage(t, priest, 2);
            },
        ),
        (
            "603.8 with 610.3: Porphyry Nodes, the last creature sacrificed before the loop starts",
            2,
            std2,
            |t| {
                let priest = priest_with_elves(t);
                t.battlefield(P0, "Porphyry Nodes");
                t.g.recompute();
                t.g.sacrifice(priest, P1);
            },
        ),
        (
            "603.8 with 610.3: Endangered Armodon in the state after the return of a creature that the next check buries",
            2,
            std2,
            |t| {
                let priest = priest_with_elves(t);
                t.battlefield(P1, "Night of Souls' Betrayal");
                t.battlefield(P0, "Endangered Armodon");
                damage(t, priest, 1);
            },
        ),
        (
            "104.3, 614: Exquisite Archangel replaces its controller's loss",
            2,
            std2,
            |t| {
                t.battlefield(P0, "Exquisite Archangel");
                t.battlefield(P1, "Blood Artist");
                life(t, P0, 0);
            },
        ),
        (
            "702.89a, 614: umbra armor saves one creature as Rest in Peace exiles another",
            2,
            std2,
            |t| {
                let a = t.battlefield(P0, "Grizzly Bears");
                let umbra = t.battlefield(P0, "Hyena Umbra");
                attach(t, umbra, Entity::Object(a));
                let b = t.battlefield(P1, "Hill Giant");
                t.battlefield(P1, "Rest in Peace");
                t.battlefield(P1, "Blood Artist");
                damage(t, a, 3);
                damage(t, b, 3);
            },
        ),
        (
            "801: Blood Artist sees only deaths within its controller's range",
            5,
            ranged,
            |t| {
                t.battlefield(P0, "Blood Artist");
                let a = t.battlefield(P1, "Grizzly Bears");
                let b = t.battlefield(P2, "Grizzly Bears");
                damage(t, a, 2);
                damage(t, b, 2);
            },
        ),
        ("809.5b: an emperor loses, and their team", 6, emperor, |t| {
            t.battlefield(P0, "Blood Artist");
            life(t, P1, 0);
        }),
        ("Free-for-All: the active player loses", 4, ffa, |t| {
            t.battlefield(P0, "Blood Artist");
            t.battlefield(P1, "Zulaport Cutthroat");
            t.battlefield(P2, "Blood Artist");
            life(t, P0, 0);
        }),
        (
            "Two-Headed Giant: Grave Pact and the teammate's creature",
            4,
            two_headed,
            |t| {
                t.battlefield(P0, "Grave Pact");
                let b = t.battlefield(P2, "Grizzly Bears");
                t.battlefield(P1, "Hill Giant");
                damage(t, b, 2);
            },
        ),
        // 702.158b: sector designations are lost with the last permanent with space sculptor
        // (704.5i), which isn't a state-based action; 704.5u.
        ("a dying Space Beleren and creatures in sectors", 3, ffa, |t| {
            let (_, giant, lions) = in_sectors(t);
            damage(t, giant, 3);
            // A creature without a sector loses the one chosen for it at once.
            t.battlefield(P2, "Grizzly Bears");
            sector(t, lions, "gamma");
        }),
        ("a dying Space Beleren and another", 3, ffa, |t| {
            in_sectors(t);
            t.battlefield(P2, "Space Beleren");
            t.battlefield(P2, "Grizzly Bears");
        }),
        (
            "a dying Space Beleren with its ability on the stack",
            3,
            ffa,
            |t| {
                let (beleren, ..) = in_sectors(t);
                counters(t, beleren, "loyalty", 1);
                t.set_step(P0, mtg_engine::turn::Step::PrecombatMain);
                let _ = t.activate(P0, beleren, 1, &[]).expect("a loyalty ability");
                t.battlefield(P2, "Grizzly Bears");
            },
        ),
        ("the only Space Beleren's controller loses", 3, ffa, |t| {
            t.battlefield(P0, "Space Beleren");
            let giant = t.battlefield(P1, "Hill Giant");
            sector(t, giant, "alpha");
            t.battlefield(P2, "Savannah Lions");
            life(t, P0, 0);
        }),
        // (The ability ceases to exist as its controller leaves the game, 800.4a.)
        (
            "the only Space Beleren's controller loses with its ability on the stack",
            3,
            ffa,
            |t| {
                let beleren = t.battlefield(P0, "Space Beleren");
                let giant = t.battlefield(P1, "Hill Giant");
                sector(t, giant, "alpha");
                t.set_step(P0, mtg_engine::turn::Step::PrecombatMain);
                let _ = t.activate(P0, beleren, 1, &[]).expect("a loyalty ability");
                life(t, P0, 0);
            },
        ),
        // A phased-out Beleren is treated as though it doesn't exist (702.26b).
        (
            "a dying Space Beleren, another phased out and a phased-out creature in a sector",
            3,
            ffa,
            |t| {
                let (_, _, lions) = in_sectors(t);
                let other = t.battlefield(P1, "Space Beleren");
                t.g.recompute();
                mtg_engine::kw::phasing::phase_out(&mut t.g, vec![other, lions]);
            },
        ),
        // What a check does to permanents that leave in it, which nothing observes
        // (`known.rs`), and a token that leaves phased out (702.26k).
        (
            "Free-for-All: a player loses as the creature their Aura enchants dies",
            3,
            ffa,
            |t| {
                let bears = t.battlefield(P0, "Grizzly Bears");
                let pacifism = t.battlefield(P1, "Pacifism");
                attach(t, pacifism, Entity::Object(bears));
                damage(t, bears, 2);
                life(t, P1, 0);
            },
        ),
        (
            "Free-for-All: a player loses whose creature has counters and would get a sector",
            3,
            ffa,
            |t| {
                t.battlefield(P0, "Space Beleren");
                let wurm = t.battlefield(P1, "Craw Wurm");
                counters(t, wurm, "+1/+1", 2);
                counters(t, wurm, "-1/-1", 1);
                life(t, P1, 0);
            },
        ),
        (
            "Rest in Peace exiles a creature that would get a sector",
            2,
            std2,
            |t| {
                t.battlefield(P0, "Space Beleren");
                t.battlefield(P0, "Rest in Peace");
                let bears = t.battlefield(P1, "Grizzly Bears");
                damage(t, bears, 2);
            },
        ),
        (
            "Free-for-All: a player with a phased-out token loses",
            3,
            ffa,
            |t| {
                let token = t.battlefield(P1, "Grizzly Bears");
                t.g.objects[token.0 as usize].kind = mtg_engine::object::ObjKind::Token;
                t.g.recompute();
                mtg_engine::kw::phasing::phase_out(&mut t.g, vec![token]);
                life(t, P1, 0);
            },
        ),
        (
            "Free-for-All: a player with an ability on the stack loses as another's triggers",
            3,
            ffa,
            |t| {
                let sorcerer = t.battlefield(P1, "Prodigal Sorcerer");
                let bears = t.battlefield(P0, "Grizzly Bears");
                t.battlefield(P2, "Blood Artist");
                t.activate(P1, sorcerer, 0, &[Entity::Player(P0)])
                    .expect("an ability on the stack");
                damage(t, bears, 2);
                life(t, P1, 0);
            },
        ),
    ]
}

fn sector(t: &mut TestGame, id: ObjectId, sector: &str) {
    t.g.objects[id.0 as usize].sector = Some(sector.into());
}

/// P0's Space Beleren with no loyalty, and P1's and P2's creatures in alpha and beta sectors.
fn in_sectors(t: &mut TestGame) -> (ObjectId, ObjectId, ObjectId) {
    let beleren = t.battlefield(P0, "Space Beleren");
    let giant = t.battlefield(P1, "Hill Giant");
    let lions = t.battlefield(P2, "Savannah Lions");
    sector(t, giant, "alpha");
    sector(t, lions, "beta");
    counters(t, beleren, "loyalty", 0);
    (beleren, giant, lions)
}

/// The records of the settle loops as a board settles, or `None` if building it panics.
fn settle_loops(players: usize, config: fn() -> GameConfig, build: Build) -> Option<Vec<J>> {
    let records: Arc<Mutex<Vec<J>>> = Arc::default();
    let r2 = records.clone();
    let built = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut t = TestGame::with_config(players, config());
        build(&mut t);
        t.g.recompute();
        mtg_engine::settle_export::set_sink(Some(Box::new(move |r: J| {
            r2.lock().unwrap_or_else(|e| e.into_inner()).push(r);
        })));
        t.g.settle();
        mtg_engine::settle_export::set_sink(None);
    }));
    mtg_engine::settle_export::set_sink(None);
    built.ok()?;
    let recs = std::mem::take(&mut *records.lock().unwrap_or_else(|e| e.into_inner()));
    Some(recs)
}

/// Builds every board, settles it with the recording on, and compares the settle loops.
pub fn run(opts: &Opts) -> Tally {
    let mut tally = Tally::default();
    for (label, n, config, build) in boards() {
        let Some(recs) = settle_loops(n, config, build) else {
            tally.error(&format!("board panicked: {label}"));
            continue;
        };
        if recs.is_empty() {
            tally.error(&format!("board settled without doing anything: {label}"));
        }
        for (i, rec) in recs.iter().enumerate() {
            tally.record(&format!("{label} #{i}"), rec, opts);
        }
    }
    tally
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stress_boards_agree() {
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
        assert!(t.records >= boards().len());
    }

    /// Sector designations kept though no space sculptor remains, or lost though one does (on
    /// the battlefield or as the source of an ability on the stack, CR 702.158b), are a
    /// disagreement.
    #[test]
    fn sectors_kept_or_lost_wrongly_are_a_disagreement() {
        for (board, lost) in [
            ("a dying Space Beleren and creatures in sectors", true),
            ("a dying Space Beleren and another", false),
            ("a dying Space Beleren with its ability on the stack", false),
            ("the only Space Beleren's controller loses", true),
            (
                "the only Space Beleren's controller loses with its ability on the stack",
                true,
            ),
            (
                "a dying Space Beleren, another phased out and a phased-out creature in a sector",
                true,
            ),
        ] {
            let (_, n, config, build) = boards()
                .into_iter()
                .find(|(label, ..)| *label == board)
                .expect("a board with that label");
            let rec = settle_loops(n, config, build).expect("a board").remove(0);
            let fields = |rec: &J| -> Vec<String> {
                let found = super::super::compare_record(rec).mismatches.into_iter();
                found.map(|m| m.field).collect()
            };
            assert_eq!(fields(&rec), [""; 0], "{board}");
            let mut wrong = rec.clone();
            let check = wrong["steps"].as_array_mut().unwrap().iter_mut();
            let acted = |s: &&mut J| s["actions"].as_array().is_some_and(|a| !a.is_empty());
            let check = check.filter(|s| s["at"] == "check").find(acted);
            let actions = check.expect("a check")["actions"].as_array_mut().unwrap();
            let is_loss = |a: &J| a["a"] == "sector" && a["sector"].is_null();
            assert_eq!(actions.iter().any(is_loss), lost, "{board}");
            if lost {
                actions.retain(|a| !is_loss(a));
            } else {
                let lions = rec["steps"].as_array().unwrap().iter();
                let lions = lions
                    .filter_map(|s| s["state"]["objects"].as_array())
                    .flatten()
                    .find(|o| o["sector"] == "beta")
                    .expect("a creature in beta sector");
                actions.push(
                    serde_json::json!({"a": "sector", "object": lions["id"], "sector": null}),
                );
            }
            assert_eq!(fields(&wrong), ["actions"], "{board}");
        }
    }

    /// What the reference's check does besides to a permanent that leaves in it is explained by
    /// name, alone or beside a replacement effect, and only while that permanent leaves in the
    /// engine too.
    #[test]
    fn what_a_check_does_to_a_leaving_permanent_is_explained_only_if_it_leaves() {
        use super::super::known::*;
        for (board, leaving, why) in [
            (
                "Free-for-All: a player loses as the creature their Aura enchants dies",
                "Pacifism",
                UNATTACHED_ON_LEAVING,
            ),
            (
                "Free-for-All: a player loses whose creature has counters and would get a sector",
                "Craw Wurm",
                COUNTERS_ON_LEAVING,
            ),
            (
                "Rest in Peace exiles a creature that would get a sector",
                "Grizzly Bears",
                ZONE_REPLACEMENT,
            ),
        ] {
            let (_, n, config, build) = boards()
                .into_iter()
                .find(|(label, ..)| *label == board)
                .expect("a board with that label");
            let rec = settle_loops(n, config, build).expect("a board").remove(0);
            let explained = |rec: &J| {
                let mut out = super::super::compare_record(rec);
                explain(rec, &mut out);
                out
            };
            let out = explained(&rec);
            assert!(out.mismatches.is_empty(), "{board}: {:?}", out.mismatches);
            let named = (out.known.iter()).any(|(m, by)| m.field == "actions" && *by == why);
            assert!(named, "{board}: {:?}", out.known);
            // An engine that kept it on the battlefield.
            let first = rec["steps"].as_array().unwrap().iter();
            let id = first
                .filter_map(|s| s["state"]["objects"].as_array())
                .flatten()
                .find(|o| o["name"] == leaving)
                .expect("the permanent")["id"]
                .clone();
            let mut wrong = rec.clone();
            for step in wrong["steps"].as_array_mut().unwrap() {
                if let Some(actions) = step["actions"].as_array_mut() {
                    actions.retain(|a| a["object"] != id);
                }
            }
            let fields: Vec<String> = (explained(&wrong).mismatches.into_iter())
                .map(|m| m.field)
                .collect();
            assert!(
                fields.contains(&"actions".to_string()),
                "{board}: {fields:?}"
            );
        }
    }

    /// The looks for state triggers before and after what an "until" effect returns are each
    /// compared in the state they saw (CR 603.8, 610.3): an ability that didn't trigger there,
    /// or one that shouldn't have, is a disagreement about that look.
    #[test]
    fn a_wrong_look_at_a_state_about_to_change_is_a_disagreement() {
        // (The board; which look of the record finds the ability: a check's own or a
        // momentary one.)
        for (board, by) in [
            ("in the state before the last creature's return", "between"),
            ("sacrificed before the loop starts", "moment"),
            ("a creature that the next check buries", "moment"),
        ] {
            let (_, n, config, build) = boards()
                .into_iter()
                .find(|(label, ..)| label.ends_with(board))
                .expect("a board with that label");
            let rec = settle_loops(n, config, build).expect("a board").remove(0);
            let looks = |rec: &J| -> Vec<usize> {
                let steps = rec["steps"].as_array().unwrap().iter().enumerate();
                let looks = steps.filter(|(_, s)| s["at"] == "moment" || s["between"] == true);
                looks.map(|(i, _)| i).collect()
            };
            let fields = |rec: &J| -> Vec<(String, J, J)> {
                let found = super::super::compare_record(rec).mismatches.into_iter();
                found.map(|m| (m.step, m.engine, m.reference)).collect()
            };
            assert_eq!(fields(&rec), vec![], "{board}");
            let finder = looks(&rec)
                .into_iter()
                .find(|i| rec["steps"][*i]["new"] != serde_json::json!([]))
                .expect("a look that finds it");
            let step = &rec["steps"][finder];
            assert_eq!(by == "moment", step["at"] == "moment", "{board}");
            // The engine misses it there.
            let mut missed = rec.clone();
            let found = missed["steps"][finder]["new"].take();
            missed["steps"][finder]["new"] = serde_json::json!([]);
            let order = found[0]["order"].clone();
            for s in missed["steps"].as_array_mut().unwrap() {
                for list in ["/pending", "/state/pending_triggers"] {
                    if let Some(l) = s.pointer_mut(list).and_then(|l| l.as_array_mut()) {
                        l.retain(|t| t["order"] != order);
                    }
                }
            }
            let wrong = fields(&missed);
            assert!(
                wrong
                    .iter()
                    .any(|(_, e, r)| e == &serde_json::json!([]) && r[0][0] == found[0]["source"]),
                "{board}: {wrong:?}"
            );
            // The engine finds it in another look, whose state doesn't match its condition.
            for other in looks(&rec).into_iter().filter(|i| *i != finder) {
                let mut moved = rec.clone();
                moved["steps"][finder]["new"] = serde_json::json!([]);
                moved["steps"][other]["new"] = found.clone();
                assert!(!fields(&moved).is_empty(), "{board}: found by look {other}");
            }
        }
    }
}
