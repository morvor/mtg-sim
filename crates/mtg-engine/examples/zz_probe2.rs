//! Temporary probe (not to be committed).
#![allow(dead_code, unused_imports, unused_variables)]
use mtg_engine::ability::*;
use mtg_engine::decision::*;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::counters::PLUS1;
use mtg_engine::types::*;
use mtg_engine::*;

fn e(id: ObjectId) -> Entity {
    Entity::Object(id)
}
fn rich(t: &mut TestGame, p: PlayerId) {
    use mtg_engine::mana::ManaType::*;
    for ty in [W, U, B, R, G, C] {
        t.g.players[p.idx()].mana_pool.add_type(ty, 10);
    }
}
fn asked(t: &TestGame, from: usize) -> Vec<String> {
    t.asked()[from..]
        .iter()
        .map(|(p, d)| {
            let s = format!("{d:?}");
            format!("{p:?}: {}", s.chars().take(300).collect::<String>())
        })
        .collect()
}
fn show(t: &TestGame, from: usize, what: &str) {
    println!("-- {what}");
    for a in asked(t, from) {
        println!("     asked {a}");
    }
}
fn names(t: &TestGame) -> Vec<String> {
    t.g.stack
        .iter()
        .map(|s| t.g.obj(*s).chars.name.to_string())
        .collect()
}
fn cast(t: &mut TestGame, p: PlayerId, name: &str, targets: &[Entity]) -> ObjectId {
    if t.g.turn.active != p && t.stack_len() == 0 {
        t.set_step(p, Step::PrecombatMain);
    }
    rich(t, p);
    let c = t.hand(p, name);
    t.g.turn.priority = Some(p);
    t.cast_with(p, c, targets)
        .unwrap_or_else(|x| panic!("{name}: {x:?}"))
}
fn attack(t: &mut TestGame, a: &[(ObjectId, Entity)]) {
    let ap = t.g.turn.active;
    t.answer(ap, DecisionKind::Attackers, Answer::Attackers(a.to_vec()));
    t.advance_to(ap, Step::DeclareAttackers);
    t.settle();
}
fn lead(t: &mut TestGame, p: PlayerId, id: ObjectId) {
    let id = t.g.current(id);
    t.g.objects[id.0 as usize].is_commander = true;
    let name = t.g.obj(id).chars.name.to_string();
    t.g.players[p.idx()].commander_names.push(name.into());
    t.g.dirty = true;
    t.settle();
}
fn mv(t: &mut TestGame, id: ObjectId, z: Zone) {
    let id = t.g.current(id);
    t.g.move_object(id, z, events::MoveCause::Effect, None);
    t.settle();
}

fn pack() {
    for case in ["there", "gone", "gone and back", "countered", "remand"] {
        let mut t = TestGame::new(2);
        let pack = t.battlefield(P0, "Power Pack");
        let card = t.graveyard(P0, "Sign in Blood");
        attack(&mut t, &[(pack, P1.into())]);
        t.advance_to(P0, Step::CombatDamage);
        t.settle();
        t.resolve_all();
        if case.starts_with("gone") {
            mv(&mut t, card, Zone::Graveyard(P0));
        }
        if case == "gone and back" {
            mv(&mut t, card, Zone::Exile);
        }
        t.advance_to(P1, Step::Upkeep);
        t.advance_to(P0, Step::Upkeep);
        t.settle();
        let from = t.asked().len();
        t.answer_yes(P0, true);
        t.answer_targets(P0, &[P1.into()]);
        t.resolve();
        show(
            &t,
            from,
            &format!("pack {case}: stack {:?} zone {:?}", names(&t), t.zone(card)),
        );
        println!(
            "   graveyard {:?} exile {:?}",
            t.g.players[0]
                .graveyard
                .iter()
                .map(|o| t.g.obj(*o).chars.name.to_string())
                .collect::<Vec<_>>(),
            t.g.exile
                .iter()
                .map(|o| t.g.obj(*o).chars.name.to_string())
                .collect::<Vec<_>>()
        );
        if case == "countered" || case == "remand" {
            let top = *t.g.stack.last().unwrap();
            cast(
                &mut t,
                P1,
                if case == "remand" {
                    "Remand"
                } else {
                    "Counterspell"
                },
                &[e(top)],
            );
            t.resolve_all();
            println!("   then zone {:?}", t.zone(card));
        }
    }
}

fn throne() {
    // P0's commander fights and both die; or a sweeper kills both.
    for case in ["fight", "sweeper"] {
        let mut t = TestGame::new(2);
        let mine = t.battlefield(P0, "Isamaru, Hound of Konda");
        lead(&mut t, P0, mine);
        let theirs = t.battlefield(
            P1,
            if case == "fight" {
                "Hill Giant"
            } else {
                "Craw Wurm"
            },
        );
        cast(&mut t, P0, "Fight for the Throne", &[e(mine), e(theirs)]);
        let from = t.asked().len();
        t.resolve();
        println!(
            "{case}: after: mine {:?} theirs {:?} stack {}",
            t.zone(mine),
            t.zone(theirs),
            t.stack_len()
        );
        if case == "sweeper" {
            cast(&mut t, P0, "Damnation", &[]);
            t.resolve();
            println!(
                "   swept: mine {:?} theirs {:?} stack {}",
                t.zone(mine),
                t.zone(theirs),
                t.stack_len()
            );
        }
        t.resolve_all();
        show(
            &t,
            from,
            &format!("throne {case}: monarch {:?}", t.g.monarch),
        );
    }
}

fn beads() {
    let mut t = TestGame::new(2);
    let beads = t.battlefield(P0, "Kimoyo Beads");
    for turn in 0..5 {
        t.advance_to(P0, Step::PrecombatMain);
        let from = t.asked().len();
        t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![0]));
        t.advance_to(P0, Step::End);
        t.settle();
        show(&t, from, &format!("turn {turn}: stack {:?}", names(&t)));
        if t.stack_len() > 0 {
            // Countered.
            let top = *t.g.stack.last().unwrap();
            let c = cast(&mut t, P1, "Stifle", &[e(top)]);
            t.resolve_all();
        }
        t.clear_answers();
        t.advance_to(P1, Step::Upkeep);
        println!("  live {}", t.g.is_live(beads));
    }
}

fn crucibles() {
    let mut t = TestGame::new(2);
    let a = t.battlefield(P0, "Cosmic Crucible");
    let b = t.battlefield(P0, "Cosmic Crucible");
    for k in 0..2 {
        t.answer_yes(P0, true);
        t.answer_yes(P0, true);
        cast(&mut t, P0, "Shock", &[P1.into()]);
        t.settle();
        println!("spell {k}: stack {:?}", names(&t));
        let from = t.asked().len();
        t.resolve_all();
        show(&t, from, &format!("spell {k}: life {}", t.life(P1)));
        t.clear_answers();
    }
    // A Crucible copied by a Crucible: the token has its own once a turn.
    let mut t = TestGame::new(2);
    let a = t.battlefield(P0, "Cosmic Crucible");
    t.answer_yes(P0, true);
    cast(&mut t, P0, "Cosmic Crucible", &[]);
    t.settle();
    t.resolve_all();
    println!("crucibles {:?}", t.named_on_battlefield("Cosmic Crucible"));
    t.clear_answers();
    t.answer_yes(P0, true);
    t.answer_yes(P0, true);
    cast(&mut t, P0, "Shock", &[P1.into()]);
    t.settle();
    println!("stack {:?}", names(&t));
    let from = t.asked().len();
    t.resolve_all();
    show(&t, from, &format!("life {}", t.life(P1)));
}

fn surfers() {
    // Two Surfers: P0's hits P2 and P3's hits P0... one creature of P1's has to attack both.
    let mut t = TestGame::new(4);
    let s0 = t.battlefield(P0, "Silver Surfer, Galactus's Herald");
    let giant = t.battlefield(P1, "Hill Giant");
    t.answer_targets(P0, &[e(giant)]);
    attack(&mut t, &[(s0, P2.into())]);
    t.advance_to(P0, Step::CombatDamage);
    t.settle();
    t.resolve_all();
    // Second combat's effect made the same way: another Surfer attacks P3.
    let mut t2 = t;
    t2.advance_to(P1, Step::BeginningOfCombat);
    let o = mtg_engine::combat::attack_requirements(&t2.g);
    println!("requirements {o:?}");
    // P2 leaves.
    t2.g.player_loses(P2);
    t2.settle();
    let o = mtg_engine::combat::attack_requirements(&t2.g);
    println!("requirements once P2 left {o:?}");
}

fn thor() {
    // P1's Pariah on P0's creature: P1's damage is dealt to it.
    for pick in [0, 1] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Thor, Asgard's Avenger");
        let wurm = t.battlefield(P0, "Craw Wurm");
        let giant = t.battlefield(P0, "Hill Giant");
        cast(&mut t, P1, "Pariah", &[e(wurm)]);
        t.resolve_all();
        let from = t.asked().len();
        t.answer(P1, DecisionKind::Replacement, Answer::Index(pick));
        t.g.deal_damage(giant, P1.into(), 3, false);
        show(
            &t,
            from,
            &format!(
                "thor pick {pick}: life {} wurm damage {}",
                t.life(P1),
                t.g.obj(wurm).damage
            ),
        );
    }
    // P0's Pariah on P1's creature: P0's source damages P0.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Thor, Asgard's Avenger");
    let wurm = t.battlefield(P1, "Craw Wurm");
    let giant = t.battlefield(P0, "Hill Giant");
    cast(&mut t, P0, "Pariah", &[e(wurm)]);
    t.resolve_all();
    let from = t.asked().len();
    t.g.deal_damage(giant, P0.into(), 3, false);
    show(
        &t,
        from,
        &format!(
            "thor own pariah: life {} wurm damage {}",
            t.life(P0),
            t.g.obj(wurm).damage
        ),
    );
}

fn sacrifice() {
    // Damage to P0's planeswalker isn't moved; damage to the chosen creature stays.
    let mut t = TestGame::new(2);
    let hero = t.battlefield(P0, "Colossal Dreadmaw");
    let jace = t.battlefield(P0, "Jace Beleren");
    let giant = t.battlefield(P1, "Hill Giant");
    cast(&mut t, P0, "Heroic Sacrifice", &[e(hero)]);
    t.resolve();
    let l = t.counters(jace, "loyalty");
    t.g.deal_damage_batch(
        vec![
            (giant, e(jace), 1),
            (giant, e(hero), 1),
            (giant, P0.into(), 1),
        ],
        false,
    );
    println!(
        "jace {} -> {} hero {} life {}",
        l,
        t.counters(jace, "loyalty"),
        t.g.obj(hero).damage,
        t.life(P0)
    );
}

fn jocasta() {
    // Two commanders attack.
    let mut t = TestGame::new(2);
    let j = t.graveyard(P0, "Jocasta, Automaton Avenger");
    let ranks = t.graveyard(P0, "Endless Ranks of HYDRA");
    let a = t.battlefield(P0, "Akroma, Vision of Ixidor");
    let b = t.battlefield(P0, "Krark, the Thumbless");
    lead(&mut t, P0, a);
    lead(&mut t, P0, b);
    attack(&mut t, &[(a, P1.into()), (b, P1.into())]);
    println!("two commanders: stack {:?}", names(&t));
    rich(&mut t, P0);
    let from = t.asked().len();
    t.answer_yes(P0, true)
        .answer_yes(P0, true)
        .answer_yes(P0, true);
    t.resolve_all();
    show(
        &t,
        from,
        &format!("jocasta {:?} ranks {:?}", t.zone(j), t.zone(ranks)),
    );
}

fn zones(t: &TestGame, name: &str) -> String {
    let on = |v: &Vec<ObjectId>| {
        v.iter()
            .filter(|o| t.g.obj(**o).chars.name == name || t.g.obj(**o).chars.name.contains(name))
            .count()
    };
    let mut s = format!(
        "stack {} battlefield {} exile {}",
        on(&t.g.stack),
        on(&t.g.battlefield),
        on(&t.g.exile)
    );
    for (i, p) in t.g.players.iter().enumerate() {
        s += &format!(
            " | P{i}: hand {} graveyard {} library {}",
            on(&p.hand),
            on(&p.graveyard),
            on(&p.library)
        );
    }
    s
}

fn stale() {
    for gone in [false, true] {
        let mut t = TestGame::new(2);
        let shock = cast(&mut t, P1, "Shock", &[P0.into()]);
        let q = cast(&mut t, P0, "Spell Queller", &[]);
        t.answer_targets(P0, &[e(shock)]);
        t.resolve();
        t.settle();
        t.resolve_all();
        let q = t.g.current(q);
        println!("queller: {:?} shock {:?}", t.zone(q), t.zone(shock));
        if gone {
            mv(&mut t, shock, Zone::Graveyard(P1));
        }
        t.g.destroy(q, None);
        t.settle();
        let from = t.asked().len();
        t.answer_yes(P1, true).answer_targets(P1, &[P0.into()]);
        t.resolve();
        show(
            &t,
            from,
            &format!("queller, shock gone {gone}: {}", zones(&t, "Shock")),
        );
    }
    for (name, life) in [
        ("Sproutback Trudge", true),
        ("Syrix, Carrier of the Flame", false),
    ] {
        for gone in [false, true] {
            let mut t = TestGame::new(2);
            let c = t.graveyard(P0, name);
            if life {
                t.set_step(P0, Step::PrecombatMain);
                t.g.gain_life(P0, 3);
                t.advance_to(P0, Step::End);
            } else {
                let ph = t.battlefield(P0, "Shivan Phoenix");
                t.g.destroy(ph, None);
            }
            t.settle();
            println!("{name}: stack {:?}", names(&t));
            if gone {
                mv(&mut t, c, Zone::Exile);
            }
            rich(&mut t, P0);
            let from = t.asked().len();
            t.answer_yes(P0, true);
            for _ in 0..t.stack_len() {
                t.resolve();
                if t.g.stack.iter().any(|s| t.g.obj(*s).chars.name == name) {
                    break;
                }
            }
            show(
                &t,
                from,
                &format!("{name} gone {gone}: {}", zones(&t, name)),
            );
        }
    }
}

fn finale() {
    // The same split card targeted twice.
    let mut t = TestGame::new(2);
    let c = t.graveyard(P0, "Integrity // Intervention");
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.battlefield(P1, "Craw Wurm");
    rich(&mut t, P0);
    let f = t.hand(P0, "Finale of Promise");
    t.answer_yes(P0, true).answer_yes(P0, true);
    let from = t.asked().len();
    let r = t
        .cast(P0, f)
        .x(6)
        .targets(&[e(c)])
        .targets(&[e(c)])
        .try_go();
    println!("{r:?}");
    t.clear_answers();
    t.answer_yes(P0, true)
        .answer_yes(P0, true)
        .answer_yes(P0, true)
        .answer_yes(P0, true);
    t.resolve();
    show(
        &t,
        from,
        &format!("finale twice: {} {:?}", zones(&t, "Int"), names(&t)),
    );
    // The sorcery exiled to pay for the instant.
    for order in [vec![0usize, 1], vec![1, 0]] {
        let mut t = TestGame::new(2);
        let pyre = t.graveyard(P0, "Harvest Pyre");
        let loot = t.graveyard(P0, "Faithless Looting");
        let bears = t.battlefield(P1, "Craw Wurm");
        rich(&mut t, P0);
        let f = t.hand(P0, "Finale of Promise");
        let from = t.asked().len();
        let r = t
            .cast(P0, f)
            .x(3)
            .targets(&[e(pyre)])
            .targets(&[e(loot)])
            .try_go();
        println!("{r:?}");
        t.clear_answers();
        t.answer(P0, DecisionKind::Order, Answer::Indices(order.clone()));
        t.answer(P0, DecisionKind::X, Answer::Number(1));
        t.answer_yes(P0, true)
            .answer_yes(P0, true)
            .answer_yes(P0, true)
            .answer_yes(P0, true);
        t.answer_targets(P0, &[e(bears)]);
        t.resolve();
        show(
            &t,
            from,
            &format!(
                "finale pyre {order:?}: looting {} pyre {} {:?}",
                zones(&t, "Faithless Looting"),
                zones(&t, "Harvest Pyre"),
                names(&t)
            ),
        );
    }
}

fn pyre() {
    for n in 0..2usize {
        for x in 0..2i64 {
            let mut t = TestGame::new(2);
            let pyre = t.graveyard(P0, "Harvest Pyre");
            for _ in 0..n {
                t.graveyard(P0, "Forest");
            }
            let bears = t.battlefield(P1, "Craw Wurm");
            rich(&mut t, P0);
            let f = t.hand(P0, "Finale of Promise");
            t.cast(P0, f).x(3).targets(&[e(pyre)]).targets(&[]).go();
            t.clear_answers();
            t.answer(P0, DecisionKind::X, Answer::Number(x));
            t.answer_yes(P0, true)
                .answer_yes(P0, true)
                .answer_yes(P0, true)
                .answer_yes(P0, true);
            t.answer_targets(P0, &[e(bears)]);
            let from = t.asked().len();
            t.resolve();
            show(&t, from, &format!("pyre n {n} x {x}: {:?}", names(&t)));
            println!(
                "{}",
                t.dump_log()
                    .lines()
                    .rev()
                    .take(6)
                    .collect::<Vec<_>>()
                    .join("\n")
            );
            // From hand, paid for.
            let mut t = TestGame::new(2);
            for _ in 0..n {
                t.graveyard(P0, "Forest");
            }
            let bears = t.battlefield(P1, "Craw Wurm");
            rich(&mut t, P0);
            let f = t.hand(P0, "Harvest Pyre");
            println!(
                "from hand: {:?}",
                t.cast(P0, f).x(x).targets(&[e(bears)]).try_go()
            );
        }
    }
}

fn surge() {
    for gone in [false, true] {
        let mut t = TestGame::new(2);
        let shock = t.graveyard(P0, "Shock");
        let bears = t.battlefield(P0, "Grizzly Bears");
        cast(&mut t, P0, "Surge to Victory", &[e(shock)]);
        t.resolve();
        println!("shock {:?}", t.zone(shock));
        if gone {
            mv(&mut t, shock, Zone::Hand(P0));
        }
        attack(&mut t, &[(bears, P1.into())]);
        t.advance_to(P0, Step::CombatDamage);
        t.settle();
        println!("stack {:?}", names(&t));
        let from = t.asked().len();
        t.answer_yes(P0, true)
            .answer_yes(P0, true)
            .answer_targets(P0, &[P1.into()]);
        if t.stack_len() > 0 {
            t.resolve();
        }
        show(
            &t,
            from,
            &format!(
                "surge gone {gone}: {} stack {:?}",
                zones(&t, "Shock"),
                names(&t)
            ),
        );
    }
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    for x in a {
        match x.as_str() {
            "pack" => pack(),
            "throne" => throne(),
            "beads" => beads(),
            "crucibles" => crucibles(),
            "surfers" => surfers(),
            "thor" => thor(),
            "sacrifice" => sacrifice(),
            "jocasta" => jocasta(),
            "stale" => stale(),
            "finale" => finale(),
            "surge" => surge(),
            "pyre" => pyre(),
            _ => println!("? {x}"),
        }
    }
}
