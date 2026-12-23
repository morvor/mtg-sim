//! (b) Scenarios: the reference's own test inputs (`crates/mtg-combat-ref/tests/combat`),
//! rebuilt in the engine with real cards where possible and played through combat with
//! `TestGame`; every combat decision point is compared.

use super::{Opts, Tally};
use mtg_engine::testing::*;
use mtg_engine::types::*;

type Build = fn(&mut TestGame);

fn pl(p: PlayerId) -> Entity {
    Entity::Player(p)
}

fn o(x: ObjectId) -> Entity {
    Entity::Object(x)
}

fn attach(t: &mut TestGame, aura: ObjectId, to: ObjectId) {
    t.g.attach(aura, Entity::Object(to));
    t.g.dirty = true;
}

fn tap(t: &mut TestGame, id: ObjectId) {
    t.g.objects[id.0 as usize].tapped = true;
    t.g.dirty = true;
}

fn counter(t: &mut TestGame, id: ObjectId, kind: &str, n: u32) {
    t.g.objects[id.0 as usize].counters.insert(kind.into(), n);
    t.g.dirty = true;
}

fn loyalty(t: &mut TestGame, id: ObjectId, n: u32) {
    counter(t, id, counters::LOYALTY, n);
}

fn damage_answer(t: &mut TestGame, p: PlayerId, v: &[i64]) {
    t.answer(
        p,
        DecisionKind::Damage,
        mtg_engine::decision::Answer::Numbers(v.to_vec()),
    );
}

/// The scenarios: (label, builder). Each builder sets up the board and plays a combat.
/// Several declare something illegal on purpose: the engine must refuse it and declare a
/// legal one, which the reference then checks.
pub fn scenarios() -> Vec<(&'static str, Build)> {
    vec![
        ("vanilla attack and block", |t| {
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Hill Giant");
            let x = t.battlefield(P1, "Hill Giant");
            t.attack(&[(a, pl(P1)), (b, pl(P1))], &[(x, a)]);
        }),
        // cards.rs lure: all creatures able to block the lured creature do so.
        ("Lure: the able creatures must block it", |t| {
            let a = t.battlefield(P0, "Grizzly Bears");
            let l = t.battlefield(P0, "Lure");
            attach(t, l, a);
            let b = t.battlefield(P0, "Hill Giant");
            let e = t.battlefield(P1, "Llanowar Elves");
            let w = t.battlefield(P1, "Craw Wurm");
            tap(t, w);
            let s = t.battlefield(P1, "Wall of Stone");
            let _ = e;
            // The Wall blocks the Giant instead: illegal, the engine declares a legal block.
            t.attack(&[(a, pl(P1)), (b, pl(P1))], &[(e, a), (s, b)]);
        }),
        ("Lure on a flyer", |t| {
            let a = t.battlefield(P0, "Serra Angel");
            let l = t.battlefield(P0, "Lure");
            attach(t, l, a);
            let x = t.battlefield(P1, "Grizzly Bears");
            let y = t.battlefield(P1, "Giant Spider");
            t.attack(&[(a, pl(P1))], &[(y, a), (x, a)]);
        }),
        // cards.rs lure: a blocker whose cost to block is paid must still block the lured
        // creature (README reading 1).
        ("Lure and a paid block tax", |t| {
            t.lands(P1, "Plains", 1);
            let a = t.battlefield(P0, "Archangel of Tithes");
            let l = t.battlefield(P0, "Lure");
            attach(t, l, a);
            let b = t.battlefield(P0, "Hill Giant");
            let x = t.battlefield(P1, "Giant Spider");
            t.attack(&[(a, pl(P1)), (b, pl(P1))], &[(x, b)]);
        }),
        // cards.rs gaeas_protector: must be blocked if able (by one creature).
        ("Gaea's Protector unblocked", |t| {
            let a = t.battlefield(P0, "Gaea's Protector");
            let _x = t.battlefield(P1, "Grizzly Bears");
            let _y = t.battlefield(P1, "Hill Giant");
            t.attack(&[(a, pl(P1))], &[]);
        }),
        ("Gaea's Protector blocked by two", |t| {
            let a = t.battlefield(P0, "Gaea's Protector");
            let x = t.battlefield(P1, "Grizzly Bears");
            let y = t.battlefield(P1, "Hill Giant");
            t.attack(&[(a, pl(P1))], &[(x, a), (y, a)]);
        }),
        // cards.rs crashing_boars: the chosen creature blocks it if able.
        ("Crashing Boars", |t| {
            let a = t.battlefield(P0, "Crashing Boars");
            let b = t.battlefield(P0, "Grizzly Bears");
            let x = t.battlefield(P1, "Hill Giant");
            let _y = t.battlefield(P1, "Llanowar Elves");
            t.answer_choose(P1, &[o(x)]);
            t.attack(&[(a, pl(P1)), (b, pl(P1))], &[(x, b)]);
        }),
        // cards.rs archangel_of_tithes: attack tax while untapped.
        ("Archangel of Tithes taxes attacks", |t| {
            t.lands(P0, "Plains", 2);
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Hill Giant");
            let _x = t.battlefield(P1, "Archangel of Tithes");
            t.attack(&[(a, pl(P1)), (b, pl(P1))], &[]);
        }),
        ("Archangel of Tithes taxes blocks while attacking", |t| {
            t.lands(P1, "Plains", 1);
            let a = t.battlefield(P0, "Archangel of Tithes");
            let b = t.battlefield(P0, "Grizzly Bears");
            let x = t.battlefield(P1, "Hill Giant");
            t.attack(&[(a, pl(P1)), (b, pl(P1))], &[(x, b)]);
        }),
        // cards.rs master_of_cruelties_attacks_alone.
        ("Master of Cruelties can only attack alone", |t| {
            let a = t.battlefield(P0, "Master of Cruelties");
            let b = t.battlefield(P0, "Grizzly Bears");
            t.attack(&[(a, pl(P1)), (b, pl(P1))], &[]);
        }),
        // Conditional requirements (README reading 24): a cost, a limit and a group. Each
        // declares what one of the creatures left home stops.
        ("Magnetic Web and an unpaid Phyrexian Marauder", |t| {
            t.battlefield(P0, "Magnetic Web");
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Phyrexian Marauder");
            counter(t, a, "magnet", 1);
            counter(t, b, "magnet", 1);
            counter(t, b, "+1/+1", 2);
            t.attack(&[(a, pl(P1))], &[]);
        }),
        ("War's Toll and Silent Arbiter", |t| {
            let a = t.battlefield(P0, "Grizzly Bears");
            let _b = t.battlefield(P0, "Hill Giant");
            t.battlefield(P1, "War's Toll");
            t.battlefield(P1, "Silent Arbiter");
            t.attack(&[(a, pl(P1))], &[]);
        }),
        (
            "Crawlspace, a creature that must attack and Ekundu Cyclops",
            |t| {
                let a = t.battlefield(P0, "Crazed Goblin");
                let _c = t.battlefield(P0, "Ekundu Cyclops");
                let b = t.battlefield(P0, "Grizzly Bears");
                t.battlefield(P1, "Crawlspace");
                t.attack(&[(a, pl(P1)), (b, pl(P1))], &[]);
            },
        ),
        ("War's Toll and two Orcish Conscripts", |t| {
            let a = t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P0, "Orcish Conscripts");
            t.battlefield(P0, "Orcish Conscripts");
            t.battlefield(P1, "War's Toll");
            t.attack(&[(a, pl(P1))], &[]);
        }),
        ("Viashino Bey and Propaganda", |t| {
            t.lands(P0, "Mountain", 4);
            let a = t.battlefield(P0, "Viashino Bey");
            let b = t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P0, "Hill Giant");
            t.battlefield(P1, "Propaganda");
            t.attack(&[(a, pl(P1)), (b, pl(P1))], &[]);
        }),
        // cards.rs cant_attack_alone_rulings, cr_examples 508.1c.
        ("Mogg Flunkies and Raging Kronch attack together", |t| {
            let a = t.battlefield(P0, "Mogg Flunkies");
            let b = t.battlefield(P0, "Raging Kronch");
            let x = t.battlefield(P1, "Jackal Familiar");
            let y = t.battlefield(P1, "Mogg Flunkies");
            t.attack(&[(a, pl(P1)), (b, pl(P1))], &[(x, a)]);
            let _ = y;
        }),
        ("Raging Kronch alone", |t| {
            let a = t.battlefield(P0, "Raging Kronch");
            t.attack(&[(a, pl(P1))], &[]);
        }),
        // cards.rs propaganda_and_ghostly_prison.
        ("Propaganda and Ghostly Prison", |t| {
            t.lands(P0, "Plains", 4);
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Hill Giant");
            t.battlefield(P1, "Propaganda");
            t.battlefield(P1, "Ghostly Prison");
            t.attack(&[(a, pl(P1)), (b, pl(P1))], &[]);
        }),
        // cards.rs crawlspace.
        ("Crawlspace with three attackers", |t| {
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Hill Giant");
            let c = t.battlefield(P0, "Dauthi Slayer");
            t.battlefield(P1, "Crawlspace");
            t.attack(&[(a, pl(P1)), (b, pl(P1)), (c, pl(P1))], &[]);
        }),
        // The reference's reading 24: a conditional requirement asks nothing of a creature
        // that stays home because attacking has a cost or would break a limit on attackers.
        ("War's Toll and Ghostly Prison, one attacker", |t| {
            t.lands(P0, "Plains", 6);
            let a = t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P0, "Hill Giant");
            t.battlefield(P0, "Dauthi Slayer");
            t.battlefield(P1, "War's Toll");
            t.battlefield(P1, "Ghostly Prison");
            t.attack(&[(a, pl(P1))], &[]);
        }),
        ("War's Toll and Silent Arbiter, one attacker", |t| {
            let a = t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P0, "Hill Giant");
            t.battlefield(P1, "War's Toll");
            t.battlefield(P1, "Silent Arbiter");
            t.attack(&[(a, pl(P1))], &[]);
        }),
        ("Viashino Bey and Ghostly Prison", |t| {
            t.lands(P0, "Plains", 2);
            let a = t.battlefield(P0, "Viashino Bey");
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Ghostly Prison");
            t.attack(&[(a, pl(P1))], &[]);
        }),
        // cards.rs silent_arbiter_blocks; cr_examples 508.1d.
        ("Silent Arbiter", |t| {
            let a = t.battlefield(P0, "Juggernaut");
            let b = t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P0, "Silent Arbiter");
            let x = t.battlefield(P1, "Hill Giant");
            let y = t.battlefield(P1, "Llanowar Elves");
            t.attack(&[(b, pl(P1))], &[(x, a), (y, a)]);
        }),
        // cards.rs ensnaring_bridge.
        ("Ensnaring Bridge", |t| {
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Wall of Stone");
            t.battlefield(P1, "Ensnaring Bridge");
            t.hand(P1, "Grizzly Bears");
            t.hand(P1, "Grizzly Bears");
            t.attack(&[(a, pl(P1)), (b, pl(P1))], &[]);
        }),
        // cards.rs tromokratis.
        ("Tromokratis blocked by all", |t| {
            let a = t.battlefield(P0, "Tromokratis");
            let x = t.battlefield(P1, "Hill Giant");
            let y = t.battlefield(P1, "Grizzly Bears");
            t.attack(&[(a, pl(P1))], &[(x, a), (y, a)]);
        }),
        ("Tromokratis blocked by one of two", |t| {
            let a = t.battlefield(P0, "Tromokratis");
            let x = t.battlefield(P1, "Hill Giant");
            let _y = t.battlefield(P1, "Grizzly Bears");
            t.attack(&[(a, pl(P1))], &[(x, a)]);
        }),
        // cards.rs menace_rulings.
        ("Goblin War Drums and Two-Headed Sliver", |t| {
            t.battlefield(P0, "Goblin War Drums");
            let a = t.battlefield(P0, "Two-Headed Sliver");
            let b = t.battlefield(P0, "Grizzly Bears");
            let x = t.battlefield(P1, "Hill Giant");
            let y = t.battlefield(P1, "Llanowar Elves");
            let z = t.battlefield(P1, "Grizzly Bears");
            t.attack(&[(a, pl(P1)), (b, pl(P1))], &[(x, a), (y, a), (z, b)]);
        }),
        // blockers.rs flying_and_reach, cards.rs evasion_rulings.
        ("flying and reach", |t| {
            let a = t.battlefield(P0, "Serra Angel");
            let b = t.battlefield(P0, "Shivan Dragon");
            let x = t.battlefield(P1, "Giant Spider");
            let y = t.battlefield(P1, "Grizzly Bears");
            t.attack(&[(a, pl(P1)), (b, pl(P1))], &[(x, a), (y, b)]);
        }),
        ("shadow and a creature that attacks each combat", |t| {
            let a = t.battlefield(P0, "Dauthi Slayer");
            let _b = t.battlefield(P0, "Grizzly Bears");
            let x = t.battlefield(P1, "Dauthi Slayer");
            t.attack(&[], &[(x, a)]);
        }),
        ("fear, skulk, islandwalk, horsemanship", |t| {
            let a = t.battlefield(P0, "Severed Legion");
            let b = t.battlefield(P0, "Farbog Revenant");
            let c = t.battlefield(P0, "Merfolk Spy");
            let d = t.battlefield(P0, "Wei Strike Force");
            t.battlefield(P1, "Island");
            let x = t.battlefield(P1, "Vampire Nighthawk");
            let y = t.battlefield(P1, "Hill Giant");
            let z = t.battlefield(P1, "Grizzly Bears");
            t.attack(
                &[(a, pl(P1)), (b, pl(P1)), (c, pl(P1)), (d, pl(P1))],
                &[(x, a), (y, b), (z, c)],
            );
        }),
        ("protection and first strike", |t| {
            let a = t.battlefield(P0, "White Knight");
            let b = t.battlefield(P0, "Youthful Knight");
            let x = t.battlefield(P1, "Severed Legion");
            let y = t.battlefield(P1, "Grizzly Bears");
            t.attack(&[(a, pl(P1)), (b, pl(P1))], &[(x, a), (y, b)]);
        }),
        ("double strike blocked", |t| {
            let a = t.battlefield(P0, "Fencing Ace");
            let b = t.battlefield(P0, "Kor Blademaster");
            let x = t.battlefield(P1, "Hill Giant");
            let y = t.battlefield(P1, "Mogg Flunkies");
            let z = t.battlefield(P1, "Grizzly Bears");
            t.attack(&[(a, pl(P1)), (b, pl(P1))], &[(x, a), (y, b), (z, b)]);
        }),
        // damage.rs trample tests.
        ("trample over one blocker", |t| {
            let a = t.battlefield(P0, "Garruk's Companion");
            let x = t.battlefield(P1, "Llanowar Elves");
            damage_answer(t, P0, &[1, 2]);
            t.attack(&[(a, pl(P1))], &[(x, a)]);
        }),
        ("trample over two blockers, too little to one", |t| {
            let a = t.battlefield(P0, "Ghor-Clan Rampager");
            let x = t.battlefield(P1, "Llanowar Elves");
            let y = t.battlefield(P1, "Grizzly Bears");
            damage_answer(t, P0, &[0, 2, 2]);
            t.attack(&[(a, pl(P1))], &[(x, a), (y, a)]);
        }),
        // cards.rs fog_bank_and_trample.
        ("Fog Bank blocks a trampler", |t| {
            let a = t.battlefield(P0, "Ghor-Clan Rampager");
            let x = t.battlefield(P1, "Fog Bank");
            damage_answer(t, P0, &[2, 2]);
            t.attack(&[(a, pl(P1))], &[(x, a)]);
        }),
        // cards.rs thrasta_trample_over_planeswalkers.
        ("Thrasta attacks a planeswalker", |t| {
            let a = t.battlefield(P0, "Thrasta, Tempest's Roar");
            let pw = t.battlefield(P1, "Liliana of the Veil");
            loyalty(t, pw, 3);
            let x = t.battlefield(P1, "Grizzly Bears");
            damage_answer(t, P0, &[2, 3, 2]);
            t.attack(&[(a, o(pw))], &[(x, a)]);
        }),
        ("Thrasta unblocked at a planeswalker", |t| {
            let a = t.battlefield(P0, "Thrasta, Tempest's Roar");
            let pw = t.battlefield(P1, "Liliana of the Veil");
            loyalty(t, pw, 2);
            t.attack(&[(a, o(pw))], &[]);
        }),
        (
            "a planeswalker attacked by a creature without trample",
            |t| {
                let a = t.battlefield(P0, "Hill Giant");
                let b = t.battlefield(P0, "Grizzly Bears");
                let pw = t.battlefield(P1, "Liliana of the Veil");
                loyalty(t, pw, 3);
                let x = t.battlefield(P1, "Llanowar Elves");
                t.attack(&[(a, o(pw)), (b, o(pw))], &[(x, b)]);
            },
        ),
        // cards.rs archangel_of_thune_lifelink_events; cr_examples 702.15e.
        ("two lifelinkers", |t| {
            let a = t.battlefield(P0, "Archangel of Thune");
            let b = t.battlefield(P0, "Rhox War Monk");
            let c = t.battlefield(P0, "Vampire Nighthawk");
            let x = t.battlefield(P1, "Grizzly Bears");
            t.attack(&[(a, pl(P1)), (b, pl(P1)), (c, pl(P1))], &[(x, c)]);
        }),
        // cards.rs benalish_hero_banding.
        ("Benalish Hero bands with Grizzly Bears", |t| {
            let a = t.battlefield(P0, "Benalish Hero");
            let b = t.battlefield(P0, "Grizzly Bears");
            let x = t.battlefield(P1, "Hill Giant");
            t.answer_choose(P0, &[o(b)]);
            t.attack(&[(a, pl(P1)), (b, pl(P1))], &[(x, a)]);
        }),
        ("Benalish Hero blocks two attackers' blocker", |t| {
            let a = t.battlefield(P0, "Craw Wurm");
            let x = t.battlefield(P1, "Benalish Hero");
            let y = t.battlefield(P1, "Grizzly Bears");
            t.attack(&[(a, pl(P1))], &[(x, a), (y, a)]);
        }),
        // cards.rs banding_sliver.
        ("Banding Sliver bands with a flyer", |t| {
            let a = t.battlefield(P0, "Banding Sliver");
            let b = t.battlefield(P0, "Serra Angel");
            let x = t.battlefield(P1, "Hill Giant");
            t.answer_choose(P0, &[o(b)]);
            t.attack(&[(a, pl(P1)), (b, pl(P1))], &[(x, a)]);
        }),
        // cards.rs thorn_elemental.
        ("Thorn Elemental assigns as though unblocked", |t| {
            let a = t.battlefield(P0, "Thorn Elemental");
            let x = t.battlefield(P1, "Grizzly Bears");
            t.answer_yes(P0, true);
            t.attack(&[(a, pl(P1))], &[(x, a)]);
        }),
        // cr_examples 702.164b and infect/wither results.
        ("infect, wither, toxic", |t| {
            let a = t.battlefield(P0, "Glistener Elf");
            let b = t.battlefield(P0, "Boggart Ram-Gang");
            let c = t.battlefield(P0, "Bloated Contaminator");
            let x = t.battlefield(P1, "Hill Giant");
            t.attack(&[(a, pl(P1)), (b, pl(P1)), (c, pl(P1))], &[(x, b)]);
        }),
        // cards.rs blocking_several_creatures.
        ("Palace Guard blocks two", |t| {
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Hill Giant");
            let x = t.battlefield(P1, "Palace Guard");
            t.attack(&[(a, pl(P1)), (b, pl(P1))], &[(x, a), (x, b)]);
        }),
        ("Brave the Sands: blocks an additional creature", |t| {
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Hill Giant");
            let c = t.battlefield(P0, "Llanowar Elves");
            t.battlefield(P1, "Brave the Sands");
            let x = t.battlefield(P1, "Craw Wurm");
            t.attack(
                &[(a, pl(P1)), (b, pl(P1)), (c, pl(P1))],
                &[(x, a), (x, b), (x, c)],
            );
        }),
        ("a blocker divides its damage", |t| {
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Llanowar Elves");
            let x = t.battlefield(P1, "Palace Guard");
            t.attack(&[(a, pl(P1)), (b, pl(P1))], &[(x, a), (x, b)]);
        }),
        ("Cloud Djinn can block only flyers", |t| {
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Serra Angel");
            let x = t.battlefield(P1, "Cloud Djinn");
            t.attack(&[(a, pl(P1)), (b, pl(P1))], &[(x, a)]);
        }),
        ("Juggernaut: Walls can't block it", |t| {
            let a = t.battlefield(P0, "Juggernaut");
            let x = t.battlefield(P1, "Wall of Stone");
            t.attack(&[], &[(x, a)]);
        }),
        ("Questing Beast", |t| {
            let a = t.battlefield(P0, "Questing Beast");
            let x = t.battlefield(P1, "Grizzly Bears");
            let y = t.battlefield(P1, "Hill Giant");
            t.attack(&[(a, pl(P1))], &[(x, a), (y, a)]);
        }),
        // cr_examples 510.1c: divide freely among blockers.
        ("Craw Wurm divides among two blockers", |t| {
            let a = t.battlefield(P0, "Craw Wurm");
            let x = t.battlefield(P1, "Grizzly Bears");
            let y = t.battlefield(P1, "Hill Giant");
            damage_answer(t, P0, &[1, 5]);
            t.attack(&[(a, pl(P1))], &[(x, a), (y, a)]);
        }),
        // README reading 4: requirements on the declared pairs of a band only.
        (
            "reading 4: a lured flyer in a band with Benalish Hero",
            |t| {
                let a = t.battlefield(P0, "Benalish Hero");
                let b = t.battlefield(P0, "Serra Angel");
                let l = t.battlefield(P0, "Lure");
                attach(t, l, b);
                let _x = t.battlefield(P1, "Grizzly Bears");
                t.answer_choose(P0, &[o(b)]);
                t.attack(&[(a, pl(P1)), (b, pl(P1))], &[]);
            },
        ),
        ("reading 4: blocking the band through Benalish Hero", |t| {
            let a = t.battlefield(P0, "Benalish Hero");
            let b = t.battlefield(P0, "Serra Angel");
            let l = t.battlefield(P0, "Lure");
            attach(t, l, b);
            let x = t.battlefield(P1, "Grizzly Bears");
            t.answer_choose(P0, &[o(b)]);
            t.attack(&[(a, pl(P1)), (b, pl(P1))], &[(x, a)]);
        }),
        // README reading 5: another creature's deathtouch damage makes the blocker lethal.
        (
            "reading 5: deathtouch from another attacker and trample",
            |t| {
                let a = t.battlefield(P0, "Typhoid Rats");
                let b = t.battlefield(P0, "Ghor-Clan Rampager");
                let x = t.battlefield(P1, "Palace Guard");
                damage_answer(t, P0, &[0, 4]);
                t.attack(&[(a, pl(P1)), (b, pl(P1))], &[(x, a), (x, b)]);
            },
        ),
        // README reading 7: trample when the defending player assigns (banding blocker).
        ("reading 7: a trampler blocked by Benalish Hero", |t| {
            let a = t.battlefield(P0, "Ghor-Clan Rampager");
            let x = t.battlefield(P1, "Benalish Hero");
            t.attack(&[(a, pl(P1))], &[(x, a)]);
        }),
        ("first strike against double strike", |t| {
            let a = t.battlefield(P0, "Mirri the Cursed");
            let b = t.battlefield(P0, "Boros Swiftblade");
            let x = t.battlefield(P1, "Youthful Knight");
            let y = t.battlefield(P1, "Giant Spider");
            t.attack(&[(a, pl(P1)), (b, pl(P1))], &[(y, a), (x, b)]);
        }),
    ]
}

/// Plays every scenario with recording on and compares its records.
pub fn run(opts: &Opts) -> Tally {
    let mut total = Tally::default();
    for (i, (label, build)) in scenarios().into_iter().enumerate() {
        mtg_engine::combat_export::start(8, 1000 + i as u64);
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut t = TestGame::new(2);
            build(&mut t);
        }));
        let records = mtg_engine::combat_export::finish();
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
    /// where a registered reading explains the difference (the nversion-combat-2 report).
    #[test]
    fn scenarios_agree() {
        let opts = Opts {
            show: 50,
            dump: None,
            quiet: false,
            show_known: false,
            skip_cards: false,
        };
        let t = run(&opts);
        for r in &t.reports {
            eprintln!("{r}");
        }
        assert!(t.errors.is_empty(), "{:?}", t.errors);
        assert!(t.skipped.is_empty(), "{:?}", t.skipped);
        assert_eq!(t.disagreed, 0, "{:?}", t.groups.keys().collect::<Vec<_>>());
        assert!(t.total_compared() >= scenarios().len());
        // The disagreements registered readings explain (the nversion-combat-2 report):
        // reading 7's scenario, where the engine offers the defending player trample, and
        // one of reading 24's, where the engine refuses an attack that brings a requirement
        // into force and doesn't obey it (item diff-triage-1).
        assert_eq!(
            t.readings
                .iter()
                .map(|(k, v)| (k.as_str(), *v))
                .collect::<Vec<_>>(),
            vec![
                ("banding-assigner-may-trample-over", 1),
                ("conditional-attack-requirements-in-force", 1)
            ]
        );
    }
}
