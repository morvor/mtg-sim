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
            format!("{p:?}: {}", s.chars().take(400).collect::<String>())
        })
        .collect()
}
fn shuffles(t: &TestGame) -> usize {
    t.turn_events
        .iter()
        .filter(|e| {
            matches!(
                e,
                events::Event::Shuffled { .. } | events::Event::ShuffledByAnother { .. }
            )
        })
        .count()
}
fn show(t: &TestGame, from: usize, what: &str) {
    println!("-- {what}");
    for a in asked(t, from) {
        println!("     asked {a}");
    }
}

fn angel() {
    for gone in [false, true] {
        let mut t = TestGame::new(2);
        let a = t.battlefield(P0, "Angel of Fury");
        t.g.destroy(a, None);
        t.settle();
        if gone {
            let c = t.g.current(a);
            t.g.exile_object(c, None);
        }
        let from = t.asked().len();
        t.answer_yes(P0, true);
        t.resolve();
        show(
            &t,
            from,
            &format!(
                "angel gone {gone}: zone {:?} shuffles {}",
                t.zone(t.g.current(a)),
                shuffles(&t)
            ),
        );
    }
}
fn empty_sets() {
    for yes in [true, false] {
        let mut t = TestGame::new(2);
        t.g.players[0].library.clear();
        rich(&mut t, P0);
        let c = t.hand(P0, "Petals of Insight");
        let c = t.cast_with(P0, c, &[]).unwrap();
        let from = t.asked().len();
        t.answer_yes(P0, yes);
        t.resolve();
        show(
            &t,
            from,
            &format!(
                "petals yes {yes}: zone {:?} hand {} lost {}",
                t.zone(t.g.current(c)),
                t.hand_size(P0),
                t.has_lost(P0)
            ),
        );
        let mut t = TestGame::new(2);
        t.g.players[0].library.clear();
        rich(&mut t, P0);
        let c = t.hand(P0, "Covenant of Minds");
        let c = t.cast_with(P0, c, &[Entity::Player(P1)]).unwrap();
        let from = t.asked().len();
        t.answer_yes(P1, yes);
        t.resolve();
        t.settle();
        show(
            &t,
            from,
            &format!(
                "covenant yes {yes}: zone {:?} hand {} lost {}",
                t.zone(t.g.current(c)),
                t.hand_size(P0),
                t.has_lost(P0)
            ),
        );
    }
}
fn phased() {
    for name in ["Obzedat, Ghost Council", "Teysa of the Ghost Council"] {
        for phase in [false, true] {
            let mut t = TestGame::new(2);
            let o = t.battlefield(P0, name);
            t.set_step(P0, Step::PostcombatMain);
            t.advance_to(P0, Step::End);
            t.settle();
            println!("stack {}", t.stack_len());
            if phase {
                mtg_engine::kw::phasing::phase_out(&mut t.g, vec![o]);
            }
            let from = t.asked().len();
            t.answer_yes(P0, true);
            t.resolve();
            show(
                &t,
                from,
                &format!(
                    "{name} phased {phase}: zone {:?} phased {}",
                    t.zone(t.g.current(o)),
                    t.obj_now(o).phased_out
                ),
            );
        }
    }
}
fn token() {
    for name in [
        "Sandbender Scavengers",
        "Arena Rector",
        "Sinister Concierge",
    ] {
        let mut t = TestGame::new(2);
        let o = t.battlefield(P0, name);
        let target = t.battlefield(P1, "Grizzly Bears");
        rich(&mut t, P0);
        let clone = t.hand(P0, "Clone");
        // A token copy.
        let mut ctx = mtg_engine::eval::Ctx::new(None, P0);
        ctx.targets = vec![vec![e(o)]];
        let c = t.hand(P0, "Quasiduplicate");
        t.cast_with(P0, c, &[e(o)]).unwrap();
        t.resolve();
        let tok = *t
            .named_on_battlefield(name)
            .iter()
            .find(|x| **x != o)
            .unwrap();
        t.g.destroy(tok, None);
        t.answer_targets(P0, &[e(target)]);
        t.settle();
        let from = t.asked().len();
        t.answer_yes(P0, true);
        println!("stack {}", t.stack_len());
        t.resolve_all();
        show(
            &t,
            from,
            &format!("token {name}: target {:?}", t.zone(t.g.current(target))),
        );
    }
}
fn seqs() {
    // Lamplight Phoenix gone; Surveillance Monitor sees whether evidence was collected.
    for gone in [false, true] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Surveillance Monitor");
        let p = t.battlefield(P0, "Lamplight Phoenix");
        for _ in 0..3 {
            t.graveyard(P0, "Grizzly Bears");
        }
        t.g.destroy(p, None);
        t.settle();
        if gone {
            let c = t.g.current(p);
            t.g.exile_object(c, None);
        }
        let from = t.asked().len();
        t.answer_yes(P0, true);
        t.resolve();
        show(
            &t,
            from,
            &format!(
                "phoenix gone {gone}: {:?} graveyard {} stack {}",
                t.zone(t.g.current(p)),
                t.graveyard_size(P0),
                t.stack_len()
            ),
        );
    }
    for gone in [false, true] {
        let mut t = TestGame::new(2);
        let p = t.battlefield(P0, "Sinister Concierge");
        let b = t.battlefield(P1, "Grizzly Bears");
        t.g.destroy(p, None);
        t.answer_targets(P0, &[e(b)]);
        t.settle();
        if gone {
            let c = t.g.current(p);
            t.g.exile_object(c, None);
        }
        let from = t.asked().len();
        t.answer_yes(P0, true);
        t.resolve();
        show(
            &t,
            from,
            &format!(
                "concierge gone {gone}: {:?} bears {:?}",
                t.zone(t.g.current(p)),
                t.zone(t.g.current(b))
            ),
        );
    }
    for gone in [false, true] {
        let mut t = TestGame::new(2);
        let p = t.battlefield(P0, "Ajani, Nacatl Pariah");
        let b = t.battlefield(P0, "Savannah Lions");
        t.g.destroy(b, None);
        t.settle();
        println!("stack {}", t.stack_len());
        if gone {
            t.g.destroy(p, None);
            t.settle();
        }
        let from = t.asked().len();
        t.answer_yes(P0, true);
        t.resolve();
        show(
            &t,
            from,
            &format!("ajani gone {gone}: {:?}", t.zone(t.g.current(p))),
        );
    }
    for gone in [false, true] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Neera, Wild Mage");
        rich(&mut t, P0);
        let c = t.hand(P0, "Grizzly Bears");
        let c = t.cast_with(P0, c, &[]).unwrap();
        println!("stack {}", t.stack_len());
        if gone {
            t.g.counter(c, None);
        }
        let from = t.asked().len();
        t.answer_yes(P0, true);
        t.resolve();
        show(
            &t,
            from,
            &format!("neera gone {gone}: {:?}", t.zone(t.g.current(c))),
        );
    }
}
fn terastodon() {
    let mut t = TestGame::new(2);
    let l = t.battlefield(P1, "Forest");
    t.answer_targets(P0, &[]);
    t.enter(P0, "Terastodon");
    println!("stack {}", t.stack_len());
    let from = t.asked().len();
    t.answer_yes(P0, true);
    t.resolve_all();
    show(&t, from, "terastodon without targets");
}
fn counters_probe() {
    let mut t = TestGame::new(2);
    let a = t.battlefield(P0, "Forgotten Ancient");
    t.g.add_counters(e(a), PLUS1, 3, None);
    let b = t.battlefield(P0, "Grizzly Bears");
    let c = t.battlefield(P0, "Hill Giant");
    let d = t.battlefield(P1, "Llanowar Elves");
    t.set_step(P1, Step::End);
    t.advance_to(P0, Step::Upkeep);
    t.settle();
    let from = t.asked().len();
    t.answer_yes(P0, true);
    t.answer(P0, DecisionKind::Number, Answer::Number(1));
    t.answer(P0, DecisionKind::Number, Answer::Number(1));
    t.answer(P0, DecisionKind::Number, Answer::Number(1));
    t.resolve();
    show(&t, from, "forgotten ancient");
    for name in ["Bioshift"] {
        let mut t = TestGame::new(2);
        let b = t.battlefield(P0, "Grizzly Bears");
        t.g.add_counters(e(b), PLUS1, 3, None);
        let c = t.battlefield(P0, "Hill Giant");
        rich(&mut t, P0);
        let k = t.hand(P0, name);
        t.cast_with(P0, k, &[e(b), e(c)]).unwrap();
        let from = t.asked().len();
        t.answer(P0, DecisionKind::Number, Answer::Number(2));
        t.resolve();
        show(&t, from, name);
    }
    let mut t = TestGame::new(2);
    let a = t.battlefield(P0, "Scrounging Bandar");
    t.g.add_counters(e(a), PLUS1, 1, None);
    let b = t.battlefield(P0, "Grizzly Bears");
    t.set_step(P1, Step::End);
    t.answer_targets(P0, &[e(b)]);
    t.advance_to(P0, Step::Upkeep);
    t.settle();
    let from = t.asked().len();
    t.answer_yes(P0, true);
    t.answer(P0, DecisionKind::Number, Answer::Number(1));
    t.resolve();
    show(&t, from, "bandar");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Grizzly Bears");
    let b = t.battlefield(P0, "Hill Giant");
    t.g.add_counters(e(b), PLUS1, 2, None);
    let b = t.battlefield(P0, "Hill Giant");
    t.g.add_counters(e(b), PLUS1, 2, None);
    let from = t.asked().len();
    t.enter(P0, "Aetherborn Marauder");
    t.resolve_all();
    show(&t, from, "marauder");
    let mut t = TestGame::new(2);
    let z = t.battlefield(P0, "Oozeavite");
    let b = t.battlefield(P0, "Hill Giant");
    t.g.add_counters(e(b), PLUS1, 2, None);
    t.g.add_counters(e(b), "flying", 1, None);
    rich(&mut t, P0);
    let from = t.asked().len();
    println!("{:?}", t.activate(P0, z, 0, &[]));
    t.resolve_all();
    show(&t, from, "oozeavite");
}
fn leave(t: &mut TestGame, id: ObjectId) {
    let id = t.g.current(id);
    t.g.exile_object(id, None);
    t.settle();
}
fn fixes() {
    // A
    for name in ["Obzedat, Ghost Council", "Teysa, Envoy of Ghosts"] {
        for phased in [false, true] {
            let mut t = TestGame::new(2);
            let o = t.battlefield(P0, name);
            t.set_step(P0, Step::PostcombatMain);
            t.advance_to(P0, Step::End);
            t.settle();
            if phased {
                kw::phasing::phase_out(&mut t.g, vec![o]);
            }
            let from = t.asked().len();
            t.answer_yes(P0, true);
            t.resolve_all();
            show(
                &t,
                from,
                &format!("{name} phased {phased}: {:?}", t.zone(t.g.current(o))),
            );
        }
    }
    // B, C
    for (name, token) in [
        ("Sinister Concierge", false),
        ("Sinister Concierge", true),
        ("Lamplight Phoenix", false),
        ("Lamplight Phoenix", true),
    ] {
        for gone in [false, true] {
            let mut t = TestGame::new(2);
            t.battlefield(P0, "Surveillance Monitor");
            for c in ["Hill Giant", "Craw Wurm"] {
                t.graveyard(P0, c);
            }
            let mut o = t.battlefield(P0, name);
            if token {
                rich(&mut t, P0);
                let k = t.hand(P0, "Cackling Counterpart");
                t.cast_with(P0, k, &[e(o)]).unwrap();
                t.resolve();
                o =
                    *t.g.battlefield
                        .iter()
                        .find(|x| t.g.obj(**x).is_token())
                        .unwrap();
            }
            t.g.destroy(o, None);
            t.settle();
            if gone && !token {
                leave(&mut t, o);
            }
            let from = t.asked().len();
            t.answer_yes(P0, true);
            t.resolve();
            show(
                &t,
                from,
                &format!(
                    "{name} token {token} gone {gone}: {:?} exile {} stack {}",
                    t.zone(t.g.current(o)),
                    t.g.exile.len(),
                    t.stack_len()
                ),
            );
        }
    }
    // The Phoenix itself isn't evidence.
    for other in ["Llanowar Elves", "Hill Giant"] {
        let mut t = TestGame::new(2);
        t.graveyard(P0, other);
        let o = t.battlefield(P0, "Lamplight Phoenix");
        t.g.destroy(o, None);
        t.settle();
        let from = t.asked().len();
        t.answer_yes(P0, true);
        t.resolve();
        show(
            &t,
            from,
            &format!(
                "phoenix with {other}: {:?} exile {}",
                t.zone(t.g.current(o)),
                t.g.exile.len()
            ),
        );
    }
    // Ajani, Jecht
    for gone in [false, true] {
        let mut t = TestGame::new(2);
        let a = t.battlefield(P0, "Ajani, Nacatl Pariah");
        let c = t.battlefield(P0, "Savannah Lions");
        t.g.destroy(c, None);
        t.settle();
        println!("ajani stack {}", t.stack_len());
        if gone {
            leave(&mut t, a);
        }
        let from = t.asked().len();
        t.answer_yes(P0, true);
        t.resolve();
        show(
            &t,
            from,
            &format!("ajani gone {gone}: {:?}", t.zone(t.g.current(a))),
        );
    }
    // Neera
    for gone in [false, true] {
        let mut t = TestGame::new(2);
        let a = t.battlefield(P0, "Neera, Wild Mage");
        t.library_top(P0, "Hill Giant");
        rich(&mut t, P0);
        let k = t.hand(P0, "Shock");
        let k = t.cast_with(P0, k, &[P1.into()]).unwrap();
        t.settle();
        if gone {
            t.g.counter(k, None);
            t.settle();
        }
        let from = t.asked().len();
        t.answer_yes(P0, true);
        t.answer_yes(P0, false);
        t.resolve();
        show(
            &t,
            from,
            &format!(
                "neera gone {gone}: {:?} stack {}",
                t.zone(t.g.current(k)),
                t.stack_len()
            ),
        );
    }
    // Tergrid
    for gone in [false, true] {
        let mut t = TestGame::new(2);
        let a = t.battlefield(P0, "Tergrid, God of Fright");
        let k = t.hand(P1, "Hill Giant");
        t.g.discard(P1, k, None);
        t.settle();
        if gone {
            leave(&mut t, k);
        }
        let from = t.asked().len();
        t.answer_yes(P0, true);
        t.resolve();
        show(
            &t,
            from,
            &format!("tergrid gone {gone}: {:?}", t.zone(t.g.current(k))),
        );
    }
}
fn first_real(e: &Effect) -> Option<&Effect> {
    match e {
        Effect::Seq(v) => v
            .iter()
            .find(|x| {
                !matches!(
                    x,
                    Effect::Store { .. } | Effect::StoreValue { .. } | Effect::Noop
                )
            })
            .and_then(first_real),
        e => Some(e),
    }
}
fn mays(e: &Effect, out: &mut Vec<Effect>) {
    match e {
        Effect::May { effect, .. } => out.push((**effect).clone()),
        Effect::Seq(v) => {
            if let Some(x) = v.first() {
                mays(x, out)
            }
        }
        Effect::If { then, .. } => mays(then, out),
        _ => {}
    }
}
fn gone() {
    use std::panic::*;
    let mut n = 0;
    for sc in mtg_data::cards().iter() {
        let Some(def) = CardDb::global().get(&sc.name) else {
            continue;
        };
        let f = &def.faces[0];
        for a in &f.chars.abilities {
            let body = match &a.kind {
                AbilityKind::Triggered(t) => &t.body,
                AbilityKind::Activated(t) => &t.body,
                _ => continue,
            };
            let mut found = vec![];
            mays(&body.effect, &mut found);
            let Some(m) = found.first() else { continue };
            let Some(first) = first_real(m) else { continue };
            let j = serde_json::to_value(first).unwrap();
            let (key, val) = match &j {
                serde_json::Value::Object(m) => {
                    let (k, v) = m.iter().next().unwrap();
                    (k.clone(), v.clone())
                }
                x => (x.to_string(), serde_json::Value::Null),
            };
            let about = ["what", "a", "from", "of", "source"]
                .iter()
                .filter(|k| val.get(**k).is_some_and(|v| v == "This"))
                .map(|k| k.to_string())
                .collect::<Vec<_>>();
            if about.is_empty() {
                continue;
            }
            n += 1;
            let name = def.name.clone();
            let effect = body.effect.clone();
            let r = catch_unwind(AssertUnwindSafe(|| {
                let mut t = TestGame::new(2);
                for p in [P0, P1] {
                    for c in ["Grizzly Bears", "Sol Ring", "Forest"] {
                        t.battlefield(p, c);
                        t.graveyard(p, c);
                    }
                    t.hand(p, "Shock");
                }
                let src = t.battlefield(P0, &name);
                t.g.exile_object(src, None);
                t.settle();
                let from = t.asked().len();
                let mut ctx = mtg_engine::eval::Ctx::new(Some(src), P0);
                t.g.exec(&effect, &mut ctx);
                let q: Vec<String> = t.asked()[from..]
                    .iter()
                    .filter_map(|(_, d)| match d {
                        Decision::YesNo { prompt, .. } => Some(prompt.to_string()),
                        _ => None,
                    })
                    .collect();
                q
            }));
            match r {
                Ok(q) => println!(
                    "{}\t{}\t{}\t{}",
                    if q.is_empty() { "-" } else { "ASKED" },
                    format!("{key}:{}", about.join(",")),
                    name,
                    q.join(" || ")
                ),
                Err(_) => println!("PANIC\t{key}\t{name}"),
            }
        }
    }
    println!("{n}");
}
fn done() {
    for gone in [false, true] {
        let mut t = TestGame::new(2);
        let o = t.battlefield(P0, "Megatron, Tyrant");
        t.g.lose_life(P1, 5);
        t.set_step(P0, Step::EndOfCombat);
        t.advance_to(P0, Step::PostcombatMain);
        t.settle();
        println!("megatron stack {}", t.stack_len());
        if gone {
            leave(&mut t, o);
        }
        let from = t.asked().len();
        t.answer_yes(P0, true);
        t.resolve();
        show(
            &t,
            from,
            &format!(
                "megatron gone {gone}: {:?} mana {}",
                t.zone(t.g.current(o)),
                t.g.player(P0).mana_pool.total()
            ),
        );
        let mut t = TestGame::new(2);
        let o = t.battlefield(P0, "Ratchet, Field Medic");
        t.graveyard(P0, "Sol Ring");
        t.g.gain_life(P0, 5);
        t.settle();
        println!("ratchet stack {}", t.stack_len());
        if gone {
            leave(&mut t, o);
        }
        let from = t.asked().len();
        t.answer_yes(P0, true);
        t.resolve_all();
        show(
            &t,
            from,
            &format!(
                "ratchet gone {gone}: {:?} ring {:?}",
                t.zone(t.g.current(o)),
                t.named_on_battlefield("Sol Ring")
            ),
        );
        let mut t = TestGame::new(2);
        let o = t.battlefield(P0, "Perplexing Chimera");
        let bears = t.battlefield(P0, "Grizzly Bears");
        rich(&mut t, P1);
        let k = t.hand(P1, "Shock");
        let k = t.cast_with(P1, k, &[e(bears)]).unwrap();
        t.settle();
        println!("chimera stack {}", t.stack_len());
        if gone {
            leave(&mut t, o);
        }
        let from = t.asked().len();
        t.answer_yes(P0, true);
        t.answer_yes(P0, true);
        t.answer_targets(P0, &[P1.into()]);
        t.resolve();
        show(
            &t,
            from,
            &format!(
                "chimera gone {gone}: spell controller {:?}",
                t.obj_now(k).controller
            ),
        );
        t.resolve_all();
        println!("   life {} bears {}", t.life(P1), t.on_battlefield(bears));
        let mut t = TestGame::new(2);
        let bears = t.battlefield(P0, "Grizzly Bears");
        t.answer_targets(P0, &[e(bears)]);
        let o = t.enter(P0, "Magitek Scythe");
        println!("scythe stack {}", t.stack_len());
        if gone {
            leave(&mut t, o);
        }
        let from = t.asked().len();
        t.answer_yes(P0, true);
        t.resolve();
        show(
            &t,
            from,
            &format!(
                "scythe gone {gone}: first strike {}",
                t.g.obj(bears)
                    .chars
                    .has_keyword(mtg_engine::keywords::KeywordKind::FirstStrike)
            ),
        );
        let mut t = TestGame::new(2);
        let o = t.battlefield(P0, "Avatar Aang");
        mtg_engine::dfc::transform(&mut t.g, o);
        t.settle();
        println!("aang is {}", t.obj_now(o).chars.name);
        t.set_step(P1, Step::End);
        t.advance_to(P0, Step::Upkeep);
        t.settle();
        println!("aang stack {}", t.stack_len());
        if gone {
            leave(&mut t, o);
        }
        let from = t.asked().len();
        t.answer_yes(P0, true);
        t.resolve();
        show(
            &t,
            from,
            &format!(
                "aang gone {gone}: life {} hand {}",
                t.life(P0),
                t.hand_size(P0)
            ),
        );
    }
}
/// Abilities offering something about the event's object, in every setting.
fn gone2() {
    use std::panic::*;
    let mut n = 0;
    for sc in mtg_data::cards().iter() {
        let Some(def) = CardDb::global().get(&sc.name) else {
            continue;
        };
        for f in def.faces.iter() {
            for a in &f.chars.abilities {
                let body = match &a.kind {
                    AbilityKind::Triggered(t) => &t.body,
                    AbilityKind::Activated(t) => &t.body,
                    _ => continue,
                };
                let mut found = vec![];
                mays(&body.effect, &mut found);
                let Some(m) = found.first() else { continue };
                let js = serde_json::to_string(m).unwrap();
                let about: Vec<&str> = [
                    "TriggerObject",
                    "TriggerLki",
                    "TriggerSpell",
                    "TriggerOtherObject",
                ]
                .into_iter()
                .filter(|k| js.contains(&format!("\"{k}\"")))
                .collect();
                if about.is_empty() {
                    continue;
                }
                n += 1;
                let name = def.name.clone();
                let effect = body.effect.clone();
                let mut res = vec![];
                for place in ["battlefield", "graveyard", "stack"] {
                    for gone in [false, true] {
                        let r = catch_unwind(AssertUnwindSafe(|| {
                            let mut t = TestGame::new(2);
                            for p in [P0, P1] {
                                for c in ["Grizzly Bears", "Sol Ring", "Forest"] {
                                    t.battlefield(p, c);
                                    t.graveyard(p, c);
                                }
                                t.hand(p, "Shock");
                            }
                            let src = t.battlefield(P0, &name);
                            let x = t.battlefield(P0, "Runeclaw Bear");
                            t.settle();
                            let mut ev = object::EventInfo {
                                object: Some(x),
                                lki: Some(x),
                                other: Some(x),
                                player: Some(P0),
                                amount: 2,
                                ..Default::default()
                            };
                            let mut now = x;
                            match place {
                                "graveyard" => {
                                    t.g.destroy(x, None);
                                    t.settle();
                                    now = t.g.current(x);
                                    ev.object = Some(now);
                                    ev.other = Some(now);
                                }
                                "stack" => {
                                    rich(&mut t, P0);
                                    let c = t.hand(P0, "Shock");
                                    now = t.cast_with(P0, c, &[P1.into()]).unwrap();
                                    ev.object = Some(now);
                                    ev.lki = Some(now);
                                    ev.spell = Some(now);
                                }
                                _ => {}
                            }
                            t.g.stack.retain(|s| *s == now);
                            if gone {
                                t.g.exile_object(now, None);
                            }
                            let from = t.asked().len();
                            let mut ctx = mtg_engine::eval::Ctx::new(Some(src), P0);
                            ctx.event = Some(ev);
                            let bears = t.named_on_battlefield("Grizzly Bears")[0];
                            ctx.targets = vec![vec![e(bears)], vec![e(bears)]];
                            t.g.exec(&effect, &mut ctx);
                            t.asked()[from..]
                                .iter()
                                .filter(|(_, d)| matches!(d, Decision::YesNo { .. }))
                                .count()
                        }));
                        res.push(match r {
                            Ok(q) => q.to_string(),
                            Err(_) => "P".into(),
                        });
                    }
                }
                let first = first_real(m).map(|x| serde_json::to_string(x).unwrap());
                println!(
                    "{}\t{}\t{}\t{}\t{}",
                    res.join(" "),
                    about.join(","),
                    name,
                    a.text,
                    first
                        .unwrap_or_default()
                        .chars()
                        .take(160)
                        .collect::<String>()
                );
            }
        }
    }
    println!("{n}");
}
fn main() {
    let all: &[(&str, fn())] = &[
        ("angel", angel),
        ("empty", empty_sets),
        ("phased", phased),
        ("token", token),
        ("seqs", seqs),
        ("terastodon", terastodon),
        ("counters", counters_probe),
        ("fixes", fixes),
        ("gone", gone),
        ("done", done),
        ("gone2", gone2),
    ];
    let want: Vec<String> = std::env::args().skip(1).collect();
    for (n, f) in all {
        if want.is_empty() || want.iter().any(|w| w == n) {
            println!("==== {n}");
            let r = std::panic::catch_unwind(f);
            if r.is_err() {
                println!("!!!! {n} panicked");
            }
        }
    }
}
