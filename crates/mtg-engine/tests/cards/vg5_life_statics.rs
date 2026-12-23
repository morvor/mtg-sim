//! Structure-coverage tests (item `verified-gap-5`): spells that gain life, and static
//! abilities about life — life paid as a cost, conditions on life totals and life gained,
//! abilities granted that gain, lose or pay life — each alone keeping a round-trip card
//! from being verified. Each case checks the affected objects and players, a decoy for
//! every qualifier, and the ability going away with its source.

use super::structure_activated_2::act;
use super::vg5_common::*;
use super::vg5_costs_common::*;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::events::MoveCause;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::CardType;
use mtg_engine::*;

use KeywordKind as K;

/// A permanent that is `p`'s commander.
fn commander(t: &mut TestGame, p: PlayerId, name: &str) -> ObjectId {
    let id = t.battlefield(p, name);
    t.g.objects[id.0 as usize].is_commander = true;
    t.g.dirty = true;
    t.g.recompute();
    id
}

fn exile(t: &mut TestGame, id: ObjectId) {
    t.g.move_object(id, Zone::Exile, MoveCause::Effect, None);
    t.resolve_all();
}

#[test]
fn life_spells() {
    cr!("119.3", "608.2c", "107.3", "118.8");
    cases(&[
        // "As an additional cost to cast this spell, sacrifice a creature. You gain life
        // equal to the sacrificed creature's toughness."
        ("Worthy Cause", |t, n| {
            ruling!("Worthy Cause", "you cannot cast it without sacrificing a creature, and you cannot sacrifice additional creatures");
            let c = pay(t, P0, n);
            t.battlefield(P0, "Sol Ring");
            let theirs = t.battlefield(P1, "Craw Wurm");
            refused(t, c, &[]);
            let w = t.battlefield(P0, "Craw Wurm");
            t.g.add_counters(obj(w), "+1/+1", 1, None);
            let b = t.battlefield(P0, "Grizzly Bears");
            t.answer_choose(P0, &[obj(w)]);
            t.cast(P0, c).go();
            chose_from(t, &[w, b]);
            assert_eq!(last_bounds(t), (1, 1), "exactly one creature");
            assert!(!t.on_battlefield(w), "sacrificed as it's cast");
            assert_eq!(t.life(P0), 20, "not resolved yet");
            t.resolve_all();
            lives(t, &[25, 20]); // toughness 5 as it last existed (power 7, mana value 6)
            assert!(t.on_battlefield(b) && t.on_battlefield(theirs));
            assert!(t.in_graveyard(P0, n), "no buyback paid");
        }),
        // "You gain X plus 3 life."
        ("Vitalizing Cascade", |t, n| {
            cast_x(t, n, 4, &[]);
            lives(t, &[27, 20]);
            cast_x(t, n, 0, &[]);
            lives(t, &[30, 20]);
        }),
        // "You gain X plus 1 life, where X is the number of green creatures on the
        // battlefield."
        ("An-Havva Inn", |t, n| {
            t.battlefield(P0, "Hill Giant");
            t.battlefield(P0, "Concordant Crossroads");
            t.graveyard(P0, "Grizzly Bears");
            cast_resolve(t, P0, n, &[]);
            lives(t, &[21, 20]); // no green creature: X is 0
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Grizzly Bears");
            t.battlefield(P1, "Craw Wurm");
            cast_resolve(t, P0, n, &[]);
            lives(t, &[25, 20]); // X is 3, whoever controls them
        }),
    ]);
}

#[test]
fn life_conditions() {
    cr!("604.2", "611.3a", "613.1f");
    cases(&[
        // "This creature has haste as long as an opponent has 10 or less life."
        ("Bloodghast", |t, n| {
            cr!("702.10b");
            *t = TestGame::new(3);
            let b = t.battlefield_sick(P0, n);
            let wizard = t.battlefield_sick(P0, "Fugitive Wizard");
            t.g.lose_life(P0, 12);
            t.g.lose_life(P1, 9);
            assert!(!kw(t, b, K::Haste), "opponents at 11 and 20; you at 8");
            assert!(!t.g.can_attack(b), "summoning sick");
            t.g.lose_life(P2, 10);
            assert!(kw(t, b, K::Haste), "one opponent at 10");
            alone(t, b);
            assert!(!t.g.can_attack(wizard), "this creature");
            attack_p1(t, &[b]);
            assert_eq!(t.life(P1), 9, "it attacked for 2");
            t.g.gain_life(P2, 1);
            assert!(kw(t, b, K::Haste), "P1 is at 9");
            t.g.gain_life(P1, 2);
            assert!(!kw(t, b, K::Haste), "both opponents at 11");
        }),
        // "Infusion — Creatures you control get +1/+0 and have trample as long as you
        // gained life this turn."
        ("Thornfist Striker", |t, n| {
            cr!("613.4c");
            let s = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let ring = t.battlefield(P0, "Sol Ring");
            t.g.gain_life(P1, 3);
            t.g.lose_life(P0, 3);
            assert_eq!((pt(t, s), pt(t, b)), ((3, 3), (2, 2)), "an opponent did");
            assert!(!kw(t, b, K::Trample));
            t.g.gain_life(P0, 1);
            assert_eq!((pt(t, s), pt(t, b)), ((4, 3), (3, 2)));
            assert!(kw(t, s, K::Trample));
            works(t, b, &[K::Trample]);
            assert_eq!(pt(t, theirs), (2, 2), "creatures you control");
            assert!(!kw(t, theirs, K::Trample) && !kw(t, ring, K::Trample));
            let later = t.battlefield(P0, "Hill Giant");
            assert_eq!(pt(t, later), (4, 3), "one that comes later too");
            t.g.gain_life(P0, 1);
            assert_eq!(pt(t, b), (3, 2), "once, however often you gain life");
            after_turn(t);
            assert_eq!(pt(t, b), (2, 2), "another turn");
            assert!(!kw(t, b, K::Trample));
            t.g.gain_life(P0, 1);
            assert_eq!(pt(t, b), (3, 2), "any turn you gained life in");
            kill(t, s);
            assert_eq!(pt(t, b), (2, 2), "the Striker left");
        }),
        // "{8+} Flying, vigilance, haste. Whenever you sacrifice a land, each opponent
        // loses 2 life." (6/7)
        ("Hearthhull, the Worldseed", |t, n| {
            cr!("722.2a", "722.2b", "701.21a");
            *t = TestGame::new(3);
            let h = t.battlefield_sick(P0, n);
            t.g.add_counters(obj(h), "charge", 7, None);
            let l = t.lands(P0, "Forest", 6);
            assert!(!is_a(t, h, CardType::Creature), "seven counters");
            assert!(!kw(t, h, K::Flying) && !kw(t, h, K::Vigilance) && !kw(t, h, K::Haste));
            t.g.sacrifice(l[0], P0);
            t.resolve_all();
            lives(t, &[20, 20, 20]);
            t.g.add_counters(obj(h), "charge", 1, None);
            assert!(is_a(t, h, CardType::Creature) && is_a(t, h, CardType::Artifact));
            assert_eq!(pt(t, h), (6, 7));
            assert!(kw(t, h, K::Vigilance) && kw(t, h, K::Haste));
            works(t, h, &[K::Flying]);
            t.g.sacrifice(l[1], P0);
            t.resolve_all();
            lives(t, &[20, 18, 18]);
            let r = t.battlefield(P0, "Sol Ring");
            t.g.sacrifice(r, P0);
            let f = t.battlefield(P1, "Forest");
            t.g.sacrifice(f, P1);
            t.g.destroy(l[2], None);
            t.resolve_all();
            assert!(!t.on_battlefield(r) && !t.on_battlefield(f) && !t.on_battlefield(l[2]));
            lives(t, &[20, 18, 18]); // a nonland; an opponent's land; a land destroyed
                                     // Haste: it attacks though it came this turn; vigilance: it stays untapped.
            attack_p1(t, &[h]);
            lives(t, &[20, 12, 18]);
            assert!(!tapped(t, h));
        }),
    ]);
}

#[test]
fn life_costs_to_cast() {
    cr!("601.2b", "601.2h", "118.3", "118.8");
    cases(&[
        // "As an additional cost to cast this spell, pay 5 life or sacrifice a creature or
        // enchantment. Destroy target creature."
        ("Final Payment", |t, n| {
            let g = t.battlefield(P1, "Hill Giant");
            let anthem = t.battlefield(P1, "Glorious Anthem");
            t.battlefield(P0, "Sol Ring");
            // Paying life: the only cost that can be paid isn't a choice.
            let c = pay(t, P0, n);
            t.g.lose_life(P0, 16);
            refused(t, c, &[obj(g)]); // 4 life, nothing of yours to sacrifice
            t.g.gain_life(P0, 5);
            t.cast(P0, c).target(g).go();
            offers(t, &[obj(g)], &[obj(anthem)]);
            assert_eq!(t.life(P0), 4, "paid as it's cast");
            t.resolve_all();
            assert!(!t.on_battlefield(g));
            // Sacrificing, with 4 life: a creature or an enchantment.
            let g = t.battlefield(P1, "Hill Giant");
            let b = t.battlefield(P0, "Grizzly Bears");
            let e = t.battlefield(P0, "Glorious Anthem");
            t.answer_choose(P0, &[obj(e)]);
            cast_resolve(t, P0, n, &[obj(g)]);
            chose_from(t, &[b, e]);
            assert_eq!(last_bounds(t), (1, 1));
            assert!(!t.on_battlefield(e) && !t.on_battlefield(g) && t.on_battlefield(b));
            assert_eq!(t.life(P0), 4, "no life paid");
            // Both can be paid: a choice of the two costs.
            t.g.gain_life(P0, 1);
            let g = t.battlefield(P1, "Hill Giant");
            t.answer(P0, DecisionKind::Option, Answer::Index(1));
            cast_resolve(t, P0, n, &[obj(g)]);
            assert_eq!(last_options(t).len(), 2);
            assert!(!t.on_battlefield(b) && !t.on_battlefield(g));
            assert_eq!(t.life(P0), 5);
            let g = t.battlefield(P1, "Hill Giant");
            let b = t.battlefield(P0, "Grizzly Bears");
            t.answer(P0, DecisionKind::Option, Answer::Index(0));
            let c = pay(t, P0, n);
            t.cast(P0, c).target(g).go();
            assert_eq!(t.life(P0), 0, "all 5 life");
            assert!(t.on_battlefield(b), "nothing sacrificed");
        }),
        // "You may cast this card from your graveyard by paying 2 life and sacrificing an
        // artifact or creature in addition to paying its other costs."
        ("Wickerfolk Indomitable", |t, n| {
            cr!("601.3", "118.8a");
            let w = t.graveyard(P0, n);
            let l = t.lands(P0, "Swamp", 4);
            t.battlefield(P0, "Glorious Anthem");
            t.battlefield(P1, "Sol Ring");
            t.battlefield(P1, "Grizzly Bears");
            alt_refused(t, w, &[]); // no artifact or creature of yours
            refused(t, w, &[]); // nor for just its mana cost
            let r = t.battlefield(P0, "Sol Ring");
            let b = t.battlefield(P0, "Grizzly Bears");
            t.g.tap(r);
            t.g.lose_life(P0, 19);
            alt_refused(t, w, &[]); // 1 life
            t.g.gain_life(P0, 10);
            t.g.tap(l[0]);
            alt_refused(t, w, &[]); // three lands: its mana cost is paid too
            t.g.untap(l[0]);
            refused(t, w, &[]); // only with the additional costs
            let m = alt(t, w).expect("it may be cast from the graveyard");
            t.answer_choose(P0, &[obj(r)]);
            t.cast(P0, w).method(m).go();
            chose_from(t, &[r, b]);
            assert_eq!(last_bounds(t), (1, 1));
            assert_eq!(t.life(P0), 9, "2 life");
            assert_eq!(tapped_n(t, &l), 4);
            assert!(!t.on_battlefield(r) && t.on_battlefield(b));
            t.resolve_all();
            assert!(t.on_battlefield(w));
            // From the hand: just its mana cost.
            cast_resolve(t, P0, n, &[]);
            assert_eq!(count_named(t, P0, n), 2);
            assert_eq!(t.life(P0), 9);
            assert!(t.on_battlefield(b));
            // A creature may be the one sacrificed, on another turn; only its owner may
            // cast it, and not from exile.
            let theirs = t.graveyard(P1, n);
            let gone = t.exile(P0, n);
            assert!(alt(t, theirs).is_none() && alt(t, gone).is_none());
            let w = t.graveyard(P0, n);
            t.lands(P0, "Swamp", 4);
            let m = alt(t, w).expect("castable again");
            t.answer_choose(P0, &[obj(b)]);
            t.cast(P0, w).method(m).go();
            assert!(!t.on_battlefield(b));
            assert_eq!(t.life(P0), 7);
        }),
    ]);
}

#[test]
fn life_granted_to_all() {
    cr!("604.2", "611.3a", "613.1f", "109.5");
    cases(&[
        // "All creatures have \"At the beginning of your upkeep, sacrifice this creature
        // unless you pay 1 life.\""
        ("Vile Consumption", |t, n| {
            cr!("118.12a", "503.1a");
            let v = t.battlefield(P0, n);
            let mine = t.battlefield(P0, "Hill Giant");
            let a = t.battlefield(P1, "Grizzly Bears");
            let b = t.battlefield(P1, "Grizzly Bears");
            let r = t.battlefield(P1, "Sol Ring");
            t.answer_yes(P1, true);
            t.answer_yes(P1, false);
            upkeep(t, P1);
            assert_eq!(yes_no_asked(t, P1), 2, "once for each of P1's creatures");
            assert_eq!(yes_no_asked(t, P0), 0);
            assert_eq!(
                (t.on_battlefield(a) as u8) + (t.on_battlefield(b) as u8),
                1,
                "paid for one, sacrificed the other"
            );
            assert!(t.on_battlefield(mine) && t.on_battlefield(r));
            lives(t, &[20, 19]);
            t.answer_yes(P0, true);
            upkeep(t, P0);
            assert!(t.on_battlefield(mine));
            lives(t, &[19, 19]);
            // Vile Consumption leaves: no more upkeep triggers.
            kill(t, v);
            upkeep(t, P1);
            upkeep(t, P0);
            assert_eq!((yes_no_asked(t, P0), yes_no_asked(t, P1)), (1, 2));
            assert!(t.on_battlefield(mine));
            lives(t, &[19, 19]);
        }),
        // "Commander creatures you own get +3/+3 and have flying, deathtouch, \"Ward—Pay 3
        // life,\" and \"At the beginning of your upkeep, sacrifice a creature.\""
        ("Cultist of the Absolute", |t, n| {
            cr!("903.3", "702.21a", "613.4c", "109.5", "503.1a");
            // (The Background is a commander too: not a creature.)
            let bg = commander(t, P0, n);
            let b = commander(t, P0, "Grizzly Bears");
            let plain = t.battlefield(P0, "Hill Giant");
            let theirs = commander(t, P1, "Trained Armodon");
            for k in [K::Flying, K::Deathtouch, K::Ward] {
                assert!(kw(t, b, k), "{k:?}");
                for id in [bg, plain, theirs] {
                    assert!(!kw(t, id, k), "{k:?}");
                }
            }
            works(t, b, &[K::Flying, K::Deathtouch]);
            assert_eq!(pt(t, b), (5, 5));
            assert_eq!((pt(t, plain), pt(t, theirs)), ((3, 3), (3, 3)));
            {
                ruling!(
                    "Cultist of the Absolute",
                    "each of them will have that ability"
                );
                let l = commander(t, P0, "Savannah Lions");
                assert_eq!(pt(t, l), (5, 4));
                assert!(kw(t, l, K::Ward) && has_trigger(t, l, "sacrifice a creature"));
                exile(t, l);
            }
            // Ward—Pay 3 life: declined, the spell is countered; paid, it resolves.
            t.answer_yes(P1, false);
            cast_resolve(t, P1, "Shock", &[obj(b)]);
            assert_eq!(yes_no_asked(t, P1), 1);
            assert_eq!((damage(t, b), t.life(P1)), (0, 20));
            t.answer_yes(P1, true);
            cast_resolve(t, P1, "Shock", &[obj(b)]);
            assert_eq!((damage(t, b), t.life(P1)), (2, 17));
            cast_resolve(t, P0, "Shock", &[obj(b)]);
            assert_eq!(
                (damage(t, b), t.life(P0)),
                (4, 20),
                "your own spell: no ward"
            );
            // Your upkeep: you sacrifice any creature you control, not only the commander.
            t.battlefield(P0, "Sol Ring");
            upkeep(t, P1);
            assert!(t.on_battlefield(b) && t.on_battlefield(plain) && t.on_battlefield(theirs));
            t.answer_choose(P0, &[obj(plain)]);
            upkeep(t, P0);
            chose_from(t, &[b, plain]);
            assert!(t.on_battlefield(b) && !t.on_battlefield(plain));
            // "You own": an opponent controls it; "your upkeep" is now that player's.
            let mc = p1_steals(t, b);
            assert_eq!(pt(t, b), (5, 5));
            assert!(kw(t, b, K::Flying));
            t.answer_choose(P1, &[obj(theirs)]);
            upkeep(t, P1);
            assert!(!t.on_battlefield(theirs) && t.on_battlefield(b));
            kill(t, mc);
            // The Background leaves.
            kill(t, bg);
            assert_eq!(pt(t, b), (2, 2));
            assert!(!kw(t, b, K::Flying) && !kw(t, b, K::Ward) && !kw(t, b, K::Deathtouch));
        }),
        // "Commander creatures you own have \"Whenever an artifact or creature you control
        // is put into a graveyard from the battlefield, each opponent loses 1 life.\""
        ("Agent of the Iron Throne", |t, n| {
            cr!("903.3", "603.6c", "109.5");
            *t = TestGame::new(3);
            let bg = commander(t, P0, n); // not a creature
            t.battlefield(P0, "Hill Giant");
            commander(t, P1, "Trained Armodon");
            let r = t.battlefield(P0, "Sol Ring");
            kill(t, r);
            lives(t, &[20, 20, 20]); // no commander creature of yours
            let c = commander(t, P0, "Grizzly Bears");
            let r = t.battlefield(P0, "Sol Ring");
            kill(t, r);
            lives(t, &[20, 19, 19]);
            let g = t.battlefield(P0, "Hill Giant");
            kill(t, g);
            lives(t, &[20, 18, 18]);
            let e = t.battlefield(P0, "Glorious Anthem");
            kill(t, e);
            let g = t.battlefield(P0, "Hill Giant");
            exile(t, g);
            let g = t.battlefield(P1, "Hill Giant");
            kill(t, g);
            let r = t.battlefield(P1, "Sol Ring");
            kill(t, r);
            // An enchantment; a creature exiled; an opponent's creature and artifact (with
            // that opponent's own commander, which doesn't have the ability).
            lives(t, &[20, 18, 18]);
            {
                ruling!(
                    "Agent of the Iron Throne",
                    "each of them will have that ability"
                );
                let c2 = commander(t, P0, "Savannah Lions");
                let r = t.battlefield(P0, "Sol Ring");
                kill(t, r);
                lives(t, &[20, 16, 16]);
                exile(t, c2);
            }
            // P1 controls P0's commander: "you control" and "each opponent" are P1's.
            let mc = p1_steals(t, c);
            let r = t.battlefield(P0, "Sol Ring");
            kill(t, r);
            lives(t, &[20, 16, 16]);
            let r = t.battlefield(P1, "Sol Ring");
            kill(t, r);
            lives(t, &[19, 16, 15]);
            kill(t, mc);
            kill(t, bg);
            let r = t.battlefield(P0, "Sol Ring");
            kill(t, r);
            lives(t, &[19, 16, 15]);
        }),
        // "White creatures you control have \"{T}: You gain 1 life.\""
        ("Resplendent Mentor", |t, n| {
            cr!("602.5a");
            let m = t.battlefield(P0, n);
            let w = t.battlefield(P0, "Savannah Lions");
            let sick = t.battlefield_sick(P0, "Savannah Lions");
            let green = t.battlefield(P0, "Grizzly Bears");
            let anthem = t.battlefield(P0, "Glorious Anthem");
            let theirs = t.battlefield(P1, "Savannah Lions");
            for id in [green, anthem, theirs] {
                assert!(!has_act(t, id, "gain 1 life"));
            }
            act(t, P0, w, "gain 1 life", &[]).unwrap();
            assert!(tapped(t, w));
            assert_eq!(t.life(P0), 20, "it uses the stack");
            t.resolve_all();
            lives(t, &[21, 20]);
            assert!(act(t, P0, w, "gain 1 life", &[]).is_err(), "tapped");
            assert!(act(t, P0, sick, "gain 1 life", &[]).is_err());
            act(t, P0, m, "gain 1 life", &[]).unwrap();
            t.resolve_all();
            lives(t, &[22, 20]); // itself: it's white
            kill(t, m);
            assert!(!has_act(t, sick, "gain 1 life"));
        }),
        // "Other Caves you control have \"{T}, Pay 1 life: Add one mana of any color.\""
        ("Forgotten Monument", |t, n| {
            cr!("605.1a", "118.3");
            let m = t.battlefield(P0, n);
            let cave = t.battlefield(P0, "Captivating Cave");
            let forest = t.battlefield(P0, "Forest");
            let theirs = t.battlefield(P1, "Captivating Cave");
            for id in [m, forest, theirs] {
                assert!(!has_act(t, id, "pay 1 life"));
            }
            for (i, ty) in [
                ManaType::W,
                ManaType::U,
                ManaType::B,
                ManaType::R,
                ManaType::G,
            ]
            .into_iter()
            .enumerate()
            {
                t.answer(P0, DecisionKind::Option, Answer::Index(i));
                let before = t.g.player(P0).mana_pool.total();
                act(t, P0, cave, "pay 1 life", &[]).unwrap();
                assert_eq!(t.stack_len(), 0, "a mana ability");
                assert!(tapped(t, cave));
                assert_eq!(t.life(P0), 19 - i as i32);
                assert_eq!(t.g.player(P0).mana_pool.count(ty), 1, "{ty:?}");
                assert_eq!(t.g.player(P0).mana_pool.total(), before + 1);
                assert!(act(t, P0, cave, "pay 1 life", &[]).is_err(), "tapped");
                t.g.untap(cave);
            }
            // Two Monuments: each is an "other Cave" for the other one.
            let m2 = t.battlefield(P0, n);
            assert!(has_act(t, m, "pay 1 life") && has_act(t, m2, "pay 1 life"));
            exile(t, m2);
            assert!(!has_act(t, m, "pay 1 life") && has_act(t, cave, "pay 1 life"));
            exile(t, m);
            assert!(!has_act(t, cave, "pay 1 life"));
        }),
    ]);
}

#[test]
fn life_auras_and_equipment() {
    cr!("604.2", "613.1f", "602.2", "118.3");
    cases(&[
        // "Enchanted creature has \"{1}{B}, {T}: Target player loses 2 life.\""
        ("Claim of Erebos", |t, n| {
            cr!("602.5a", "115.1");
            let b = t.battlefield(P0, "Grizzly Bears");
            let other = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Hill Giant");
            let a = on(t, n, b);
            assert!(!has_act(t, other, "loses 2 life"));
            t.lands(P0, "Wastes", 2);
            assert!(act(t, P0, b, "loses 2 life", &[pl(P1)]).is_err(), "{{B}}");
            t.clear_answers();
            let s = t.battlefield(P0, "Swamp");
            act(t, P0, b, "loses 2 life", &[pl(P1)]).unwrap();
            offers(t, &[pl(P0), pl(P1)], &[obj(b), obj(theirs)]);
            assert!(tapped(t, b) && tapped(t, s));
            assert_eq!(untapped(t, P0, "Wastes"), 1, "{{1}}{{B}}");
            t.resolve_all();
            lives(t, &[20, 18]);
            t.lands(P0, "Swamp", 2);
            assert!(act(t, P0, b, "loses 2 life", &[pl(P1)]).is_err(), "tapped");
            t.clear_answers();
            exile(t, a);
            t.g.untap(b);
            assert!(!has_act(t, b, "loses 2 life"));
            // On another creature, the ability is that creature's controller's.
            let a = on(t, n, theirs);
            assert!(act(t, P0, theirs, "loses 2 life", &[pl(P1)]).is_err());
            t.clear_answers();
            t.lands(P1, "Swamp", 2);
            act(t, P1, theirs, "loses 2 life", &[pl(P0)]).unwrap();
            t.resolve_all();
            lives(t, &[18, 18]);
            exile(t, a);
        }),
        // "Enchanted creature has \"{1}{W}, {T}: You gain 3 life.\""
        ("Ephara's Radiance", |t, n| {
            cr!("602.5a", "109.5");
            let b = t.battlefield(P0, "Grizzly Bears");
            let other = t.battlefield(P0, "Hill Giant");
            let a = on(t, n, b);
            assert!(!has_act(t, other, "gain 3 life"));
            t.lands(P0, "Wastes", 2);
            assert!(act(t, P0, b, "gain 3 life", &[]).is_err(), "{{W}}");
            t.battlefield(P0, "Plains");
            act(t, P0, b, "gain 3 life", &[]).unwrap();
            assert!(tapped(t, b));
            assert_eq!(
                (untapped(t, P0, "Wastes"), untapped(t, P0, "Plains")),
                (1, 0)
            );
            t.resolve_all();
            lives(t, &[23, 20]);
            t.lands(P0, "Plains", 2);
            assert!(act(t, P0, b, "gain 3 life", &[]).is_err(), "tapped");
            exile(t, a);
            assert!(!has_act(t, b, "gain 3 life"));
            let theirs = t.battlefield(P1, "Hill Giant");
            on(t, n, theirs);
            assert!(act(t, P0, theirs, "gain 3 life", &[]).is_err());
            t.lands(P1, "Plains", 2);
            act(t, P1, theirs, "gain 3 life", &[]).unwrap();
            t.resolve_all();
            lives(t, &[23, 23]);
        }),
        // "Enchanted land has \"At the beginning of your upkeep, you may pay {W}{W}. If you
        // do, you gain 1 life.\""
        ("Farmstead", |t, n| {
            cr!("118.12", "503.1a", "109.5");
            let f = t.battlefield(P0, "Forest");
            let other = t.battlefield(P0, "Forest");
            let a = on(t, n, f);
            let w = t.lands(P0, "Plains", 2);
            assert!(!has_trigger(t, other, "gain 1 life"));
            upkeep(t, P1);
            assert_eq!(yes_no_asked(t, P0) + yes_no_asked(t, P1), 0, "your upkeep");
            t.answer_yes(P0, true);
            upkeep(t, P0);
            assert_eq!(yes_no_asked(t, P0), 1);
            lives(t, &[21, 20]);
            assert_eq!(tapped_n(t, &w), 2);
            t.answer_yes(P0, false);
            upkeep(t, P1);
            upkeep(t, P0);
            assert_eq!(yes_no_asked(t, P0), 2);
            lives(t, &[21, 20]);
            assert_eq!(tapped_n(t, &w), 0, "declined");
            // One Plains: {W}{W} can't be paid.
            exile(t, w[0]);
            t.lands(P0, "Wastes", 3);
            upkeep(t, P1);
            t.answer_yes(P0, true);
            upkeep(t, P0);
            lives(t, &[21, 20]);
            t.clear_answers();
            // The Aura on an opponent's land: that player's upkeep, mana and life.
            exile(t, a);
            assert!(!has_trigger(t, f, "gain 1 life"));
            let theirs = t.battlefield(P1, "Forest");
            on(t, n, theirs);
            t.lands(P1, "Plains", 2);
            t.answer_yes(P1, true);
            upkeep(t, P1);
            lives(t, &[21, 21]);
        }),
        // "Enchanted land has \"{T}, Sacrifice a creature: You gain life equal to the
        // sacrificed creature's toughness.\""
        ("Animal Boneyard", |t, n| {
            cr!("701.21a", "602.2b");
            let f = t.battlefield(P0, "Forest");
            let other = t.battlefield(P0, "Forest");
            let a = on(t, n, f);
            t.battlefield(P0, "Sol Ring");
            let theirs = t.battlefield(P1, "Craw Wurm");
            assert!(!has_act(t, other, "sacrifice a creature"));
            assert!(
                act(t, P0, f, "sacrifice a creature", &[]).is_err(),
                "no creature of yours"
            );
            assert!(!tapped(t, f));
            let w = t.battlefield(P0, "Craw Wurm");
            let b = t.battlefield(P0, "Grizzly Bears");
            t.answer_choose(P0, &[obj(w)]);
            act(t, P0, f, "sacrifice a creature", &[]).unwrap();
            chose_from(t, &[w, b]);
            assert_eq!(last_bounds(t), (1, 1));
            assert!(tapped(t, f) && !t.on_battlefield(w), "costs");
            assert_eq!(t.life(P0), 20);
            t.resolve_all();
            lives(t, &[24, 20]); // toughness 4 (power and mana value 6)
            assert!(
                act(t, P0, f, "sacrifice a creature", &[]).is_err(),
                "tapped"
            );
            assert!(t.on_battlefield(b) && t.on_battlefield(theirs));
            t.g.untap(f);
            exile(t, a);
            assert!(!has_act(t, f, "sacrifice a creature"));
        }),
        // "Enchanted land has \"{T}: Target player loses 3 life.\""
        ("Caustic Tar", |t, n| {
            cr!("115.1");
            let f = t.battlefield(P0, "Forest");
            let other = t.battlefield(P0, "Forest");
            let b = t.battlefield(P1, "Grizzly Bears");
            let a = on(t, n, f);
            assert!(!has_act(t, other, "loses 3 life"));
            act(t, P0, f, "loses 3 life", &[pl(P1)]).unwrap();
            offers(t, &[pl(P0), pl(P1)], &[obj(b)]);
            assert!(tapped(t, f));
            t.resolve_all();
            lives(t, &[20, 17]);
            assert!(act(t, P0, f, "loses 3 life", &[pl(P1)]).is_err(), "tapped");
            t.clear_answers();
            exile(t, a);
            t.g.untap(f);
            assert!(!has_act(t, f, "loses 3 life"));
        }),
        // "Equipped creature gets +1/+0 and has flying and \"Whenever this creature
        // attacks, you gain 1 life.\""
        ("Medic's Kitesail", |t, n| {
            cr!("613.4c", "508.3a", "109.5");
            let g = t.battlefield(P0, "Hill Giant");
            let b = t.battlefield(P0, "Grizzly Bears");
            let e = on(t, n, g);
            assert_eq!((pt(t, g), pt(t, b)), ((4, 3), (2, 2)));
            assert!(!kw(t, b, K::Flying));
            works(t, g, &[K::Flying]);
            declared(t, &[g, b]);
            lives(t, &[21, 20]); // the equipped one only
            main_phase(t, P0);
            declared(t, &[b]);
            assert_eq!(t.life(P0), 21, "another creature attacks");
            exile(t, e);
            assert_eq!(pt(t, g), (3, 3));
            assert!(!kw(t, g, K::Flying) && !has_trigger(t, g, "attacks"));
            // On an opponent's creature: its controller gains the life.
            t.advance_to(P1, Step::PrecombatMain);
            let theirs = t.battlefield(P1, "Hill Giant");
            on(t, n, theirs);
            let before = t.life(P1);
            declare(t, &[(theirs, pl(P0))]);
            t.advance_to(P1, Step::DeclareAttackers);
            t.resolve_all();
            assert_eq!((t.life(P0), t.life(P1)), (21, before + 1));
        }),
        // "Equipped creature gets +1/+2 and has \"Whenever this creature attacks, you gain
        // 2 life.\""
        ("Infinity Formula", |t, n| {
            cr!("613.4c", "508.3a");
            let g = t.battlefield(P0, "Hill Giant");
            let b = t.battlefield(P0, "Grizzly Bears");
            let e = on(t, n, g);
            assert_eq!((pt(t, g), pt(t, b)), ((4, 5), (2, 2)));
            declared(t, &[g, b]);
            lives(t, &[22, 20]);
            main_phase(t, P0);
            declared(t, &[b]);
            assert_eq!(t.life(P0), 22, "another creature attacks");
            exile(t, e);
            assert_eq!(pt(t, g), (3, 3));
            assert!(!has_trigger(t, g, "attacks"));
        }),
    ]);
}

#[test]
fn life_opening_hand() {
    cr!("103.6", "103.6b", "603.7", "119.3");
    cases(&[
        // "You may reveal this card from your opening hand. If you do, at the beginning of
        // the first upkeep, each opponent loses 3 life, then you gain life equal to the
        // life lost this way."
        ("Chancellor of the Dross", |t, n| {
            *t = TestGame::new(3);
            let c = t.hand(P0, n);
            t.answer_yes(P0, true);
            mtg_engine::opening_hand::opening_hand_actions(&mut t.g);
            assert_eq!(yes_no_asked(t, P0), 1);
            assert_eq!(yes_no_asked(t, P1) + yes_no_asked(t, P2), 0);
            lives(t, &[20, 20, 20]);
            assert!(is_in(t, c, Zone::Hand(P0)));
            // The next upkeep to begin is the first one, whoever's it is.
            upkeep(t, P1);
            lives(t, &[26, 17, 17]);
            assert_eq!(t.g.history.life_lost.get(&P0), None, "each opponent");
            upkeep(t, P2);
            upkeep(t, P0);
            lives(t, &[26, 17, 17]); // only the first upkeep
                                     // An opponent that can't lose life: only the life actually lost is gained.
            *t = TestGame::new(3);
            t.hand(P0, n);
            t.battlefield(P2, "Platinum Emperion");
            t.answer_yes(P0, true);
            mtg_engine::opening_hand::opening_hand_actions(&mut t.g);
            upkeep(t, P1);
            lives(t, &[23, 17, 20]);
            // Not revealed.
            *t = TestGame::new(3);
            t.hand(P0, n);
            t.answer_yes(P0, false);
            mtg_engine::opening_hand::opening_hand_actions(&mut t.g);
            assert!(t
                .asked()
                .iter()
                .any(|(p, d)| *p == P0 && matches!(d, Decision::YesNo { .. })));
            upkeep(t, P1);
            lives(t, &[20, 20, 20]);
        }),
    ]);
}
