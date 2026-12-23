//! verified-gap-5: static abilities about exile: a cost of exiling cards, abilities granted
//! by a static ability, and replacement effects that exile what would die.

#![allow(dead_code)]

use super::vg5_common::*;
use super::vg5_exile::*;
use super::vg5_exile_2::lives;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// `p` casts Seasonal Ritual (the Adventure of Rosethorn Acolyte) in their main phase, then
/// Rosethorn Acolyte ({2}{G}) from exile, which stays on the stack under what triggered.
fn acolyte_from_exile(t: &mut TestGame, p: PlayerId) -> ObjectId {
    t.set_step(p, Step::PrecombatMain);
    mana(t, p, "G");
    let c = t.hand(p, "Rosethorn Acolyte // Seasonal Ritual");
    t.cast(p, c).method(CastMethod::Half(1)).go();
    t.settle();
    assert_eq!(t.stack_len(), 1, "a spell cast from hand");
    t.resolve_all();
    let c = t.g.current(c);
    assert!(exiled(t, c));
    mana(t, p, "GCC");
    let w = ways(t, p, c);
    assert_eq!(w.len(), 1, "the creature: {w:?}");
    t.cast(p, c).method(w[0].clone()).go()
}

/// Garruk Wildspeaker with six loyalty counters, for `p`.
fn loyal(t: &mut TestGame, p: PlayerId) -> ObjectId {
    let garruk = t.battlefield(p, "Garruk Wildspeaker");
    t.g.add_counters(obj(garruk), "loyalty", 3, None);
    assert_eq!(t.counters(garruk, "loyalty"), 6);
    garruk
}

/// Deals `n` damage to `to` from `source`.
fn hits(t: &mut TestGame, source: ObjectId, to: ObjectId, n: u32) {
    t.g.deal_damage(source, obj(to), n, false);
    t.resolve_all();
    assert_eq!(damage(t, to), n as i32);
}

#[test]
fn vg5_statics_with_exile() {
    cr!("604.1", "701.13a");
    cases(&[
        ("Chill Haunting", |t, n| {
            // "As an additional cost to cast this spell, exile X creature cards from your
            // graveyard. Target creature gets -X/-X until end of turn."
            cr!("118.8", "107.3a", "601.2h");
            let cs = [(); 3].map(|_| t.graveyard(P0, "Hill Giant"));
            let opt = t.graveyard(P0, "Opt");
            let theirs = t.graveyard(P1, "Hill Giant");
            let maw = t.battlefield(P1, "Colossal Dreadmaw");
            let axe = t.battlefield(P1, "Bonesplitter");
            let c = pay(t, P0, n);
            t.answer_choose(P0, &[obj(cs[0]), obj(cs[2])]);
            t.cast(P0, c).x(2).target(maw).go();
            offers(t, &[obj(maw)], &[obj(axe)]);
            let x = t.asked().into_iter().find_map(|(_, d)| match d {
                Decision::ChooseX { min, max, .. } => Some((min, max)),
                _ => None,
            });
            assert_eq!(x, Some((0, 3)), "three creature cards");
            assert_eq!(last_choice(t), (P0, 2, 2));
            assert_eq!(last_offered(t), cs.map(obj));
            assert!(exiled(t, cs[0]) && exiled(t, cs[2]), "a cost");
            assert_eq!(t.zone(cs[1]), Zone::Graveyard(P0));
            assert_eq!(t.zone(opt), Zone::Graveyard(P0));
            assert_eq!(t.zone(theirs), Zone::Graveyard(P1));
            assert_eq!(pt(t, maw), (6, 6));
            t.resolve_all();
            assert_eq!(pt(t, maw), (4, 4));
            after_turn(t);
            assert_eq!(pt(t, maw), (6, 6));
        }),
        ("Bloodcurdler", |t, n| {
            // "Threshold — As long as there are seven or more cards in your graveyard, this
            // creature gets +1/+1 and has 'At the beginning of your end step, exile two cards
            // from your graveyard.'"
            cr!("611.3a", "613.4c", "603.2b");
            let c = t.battlefield(P0, n);
            for _ in 0..6 {
                t.graveyard(P0, "Opt");
            }
            for _ in 0..8 {
                t.graveyard(P1, "Opt");
            }
            // Six: nothing at P0's end step.
            assert_eq!(pt(t, c), (1, 1));
            p0_end(t);
            assert_eq!(t.graveyard_size(P0), 6);
            // Seven: nothing at P1's end step.
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, n);
            let other = t.battlefield(P0, "Hill Giant");
            let theirs = t.graveyard(P1, "Opt");
            let cs: Vec<_> = (0..7).map(|_| t.graveyard(P0, "Opt")).collect();
            assert_eq!((pt(&mut t, c), pt(&mut t, other)), ((2, 2), (3, 3)));
            t.set_step(P1, Step::PostcombatMain);
            t.advance_to(P1, Step::End);
            t.resolve_all();
            assert_eq!(t.graveyard_size(P0), 7);
            // P0's end step.
            t.set_step(P0, Step::PostcombatMain);
            t.advance_to(P0, Step::End);
            t.answer_choose(P0, &[obj(cs[1]), obj(cs[4])]);
            t.resolve_all();
            assert_eq!(last_choice(&t), (P0, 2, 2));
            assert_eq!(last_offered(&t).len(), 7);
            assert!(exiled(&t, cs[1]) && exiled(&t, cs[4]));
            assert_eq!(t.graveyard_size(P0), 5);
            assert_eq!(t.zone(theirs), Zone::Graveyard(P1));
            assert_eq!(pt(&mut t, c), (1, 1), "five cards");
        }),
        ("Passionate Archaeologist", |t, n| {
            // "Commander creatures you own have 'Whenever you cast a spell from exile, this
            // creature deals damage equal to that spell's mana value to target opponent.'"
            cr!("903.3", "613.1f", "603.2");
            ruling!(
                "Passionate Archaeologist",
                "each of them will have that ability"
            );
            let commander = |t: &mut TestGame, p: PlayerId, name: &str, owner: PlayerId| {
                let c = t.battlefield(p, name);
                owned_by(t, c, owner);
                t.g.objects[c.0 as usize].is_commander = true;
                c
            };
            ruling!(
                "Passionate Archaeologist",
                "a Background won't usually be counted or included"
            );
            *t = TestGame::new(3);
            // The Background is P0's other commander: not a creature.
            let arch = commander(t, P0, n, P0);
            // Not a commander; a commander P1 owns.
            t.battlefield(P0, "Vampire Nighthawk");
            commander(t, P0, "Colossal Dreadmaw", P1);
            commander(t, P0, "Lyra Dawnbringer", P0);
            t.answer_targets(P0, &[pl(P2)]);
            acolyte_from_exile(t, P0);
            t.resolve_all();
            offers(t, &[pl(P1), pl(P2)], &[pl(P0)]);
            // Lyra, with lifelink, is the damage's source.
            assert_eq!(lives(t, 3), [23, 20, 17], "mana value 3, from Lyra alone");
            // A second one has it too.
            commander(t, P0, "Hill Giant", P0);
            t.answer_targets(P0, &[pl(P1)]);
            t.answer_targets(P0, &[pl(P1)]);
            acolyte_from_exile(t, P0);
            t.resolve_all();
            assert_eq!(lives(t, 3), [26, 14, 17]);
            // P1 casting one isn't P0 casting one, and without the Background no one has it.
            acolyte_from_exile(t, P1);
            t.resolve_all();
            kill(t, arch);
            acolyte_from_exile(t, P0);
            t.resolve_all();
            assert_eq!(lives(t, 3), [26, 14, 17]);
            // One P0 owns and P1 controls: P1 is "you" for the ability it has.
            let mut t = TestGame::new(2);
            t.battlefield(P0, n);
            commander(&mut t, P1, "Hill Giant", P0);
            acolyte_from_exile(&mut t, P0);
            t.resolve_all();
            assert_eq!(lives(&t, 2), [20, 20]);
            acolyte_from_exile(&mut t, P1);
            t.resolve_all();
            assert_eq!(lives(&t, 2), [17, 20]);
        }),
        ("Kaldra Compleat", |t, n| {
            // "Equipped creature gets +5/+5 and has first strike, trample, indestructible,
            // haste, and 'Whenever this creature deals combat damage to a creature, exile that
            // creature.'" "Living weapon", "Equip {7}"
            cr!("702.92a", "613.4c", "613.1f", "510.2", "702.7b", "702.19b");
            let kws = [
                KeywordKind::FirstStrike,
                KeywordKind::Trample,
                KeywordKind::Indestructible,
                KeywordKind::Haste,
            ];
            let bears = t.battlefield(P0, "Grizzly Bears");
            let maw = t.battlefield(P1, "Colossal Dreadmaw");
            let wall = t.battlefield(P1, "Wall of Stone");
            let sword = etb(t, P0, n);
            let germ = tokens(t, P0, "Germ")[0];
            assert_eq!((pt(t, germ), pt(t, bears)), ((5, 5), (2, 2)));
            works(t, germ, &kws);
            assert!(kws.iter().all(|k| !kw(t, bears, *k)));
            // Damage that isn't combat damage.
            cast_resolve(t, P0, "Prey Upon", &[obj(germ), obj(wall)]);
            assert_eq!(damage(t, wall), 5);
            assert!(t.on_battlefield(wall));
            // It attacks the turn it came; its blocker survives 5 damage and is exiled before
            // it deals any.
            t.attack(&[(germ, pl(P1))], &[(maw, germ)]);
            t.resolve_all();
            assert!(exiled(t, maw), "a 6/6 dealt 5 damage");
            assert_eq!(damage(t, germ), 0, "first strike");
            assert_eq!(lives(t, 2), [20, 20]);
            // Moved to Grizzly Bears: a 7/7, whose 3 damage kills Hill Giant (it's in the
            // graveyard when the ability resolves) and the rest tramples over; the Germ,
            // without it, dies.
            t.advance_to(P1, Step::Upkeep);
            t.advance_to(P0, Step::PrecombatMain);
            mana(t, P0, "CCCCCCC");
            t.activate(P0, sword, 0, &[obj(bears)]).unwrap();
            t.resolve_all();
            assert!(!t.on_battlefield(germ));
            assert_eq!(pt(t, bears), (7, 7));
            let giant = t.battlefield(P1, "Hill Giant");
            t.answer(P0, DecisionKind::Damage, Answer::Numbers(vec![3, 4]));
            t.attack(&[(bears, pl(P1))], &[(giant, bears)]);
            t.resolve_all();
            assert_eq!(t.zone(giant), Zone::Graveyard(P1));
            assert_eq!(lives(t, 2), [20, 16]);
            // Without the Equipment, nothing.
            t.g.move_object(
                sword,
                Zone::Hand(P0),
                mtg_engine::events::MoveCause::Effect,
                None,
            );
            assert_eq!(pt(t, bears), (2, 2));
            assert!(kws.iter().all(|k| !kw(t, bears, *k)));
        }),
        ("Kumano's Blessing", |t, n| {
            // "Flash. Enchant creature. If a creature dealt damage by enchanted creature this
            // turn would die, exile it instead."
            cr!("614.1a", "614.6", "700.4");
            let maw = t.battlefield(P0, "Colossal Dreadmaw");
            let other = t.battlefield(P0, "Hill Giant");
            let garruk = loyal(t, P1);
            let [a, b, c, d] = [(); 4].map(|_| t.battlefield(P1, "Wall of Stone"));
            // Damage before the Aura came counts: it's about what happened this turn.
            hits(t, maw, a, 2);
            let aura = cast_resolve(t, P0, n, &[obj(maw)]);
            assert_eq!(t.obj_now(aura).attached_to, Some(obj(maw)));
            kill(t, a);
            assert!(exiled(t, a));
            hits(t, maw, b, 2);
            hits(t, other, c, 2);
            hits(t, maw, d, 2);
            kill(t, c);
            assert_eq!(t.zone(c), Zone::Graveyard(P1), "dealt damage by another");
            kill(t, b);
            assert!(exiled(t, b));
            t.g.deal_damage(maw, obj(garruk), 2, false);
            kill(t, garruk);
            assert_eq!(t.zone(garruk), Zone::Graveyard(P1), "not a creature");
            after_turn(t);
            kill(t, d);
            assert_eq!(t.zone(d), Zone::Graveyard(P1), "not this turn");
            // Lethal combat damage.
            t.advance_to(P0, Step::PrecombatMain);
            let block = t.battlefield(P1, "Hill Giant");
            t.answer(P0, DecisionKind::Damage, Answer::Numbers(vec![3, 3]));
            t.attack(&[(maw, pl(P1))], &[(block, maw)]);
            t.resolve_all();
            assert!(exiled(t, block));
            // Once the Aura is gone, no longer.
            let e = t.battlefield(P1, "Wall of Stone");
            hits(t, maw, e, 2);
            kill(t, aura);
            kill(t, e);
            assert_eq!(t.zone(e), Zone::Graveyard(P1));
        }),
        ("Kumano Faces Kakkazan // Etching of Kumano", |t, n| {
            // Etching of Kumano: "If a creature dealt damage this turn by a source you
            // controlled would die, exile it instead."
            cr!("614.1a", "614.6", "715.3");
            let saga = etb(t, P0, n);
            assert_eq!(t.life(P1), 19, "chapter I");
            let mut wall = || t.battlefield(P1, "Wall of Stone");
            let [a, b, c, d, e] = [wall(), wall(), wall(), wall(), wall()];
            let mine = t.battlefield(P0, "Wall of Stone");
            // Damage before it came: from a source P0 controlled.
            cast_resolve(t, P0, "Shock", &[obj(a)]);
            for _ in 0..2 {
                t.g.add_counters(obj(saga), "lore", 1, None);
                t.resolve_all();
            }
            let etching = t.named_on_battlefield("Etching of Kumano")[0];
            assert!(
                blinked(t, saga) && t.g.current(saga) == etching,
                "chapter III"
            );
            assert_eq!(t.obj_now(etching).controller, P0);
            assert!(!tapped(t, etching));
            kill(t, a);
            assert!(exiled(t, a), "a spell, before it came");
            // From a source P1 controlled.
            cast_resolve(t, P1, "Shock", &[obj(b)]);
            assert_eq!(damage(t, b), 2);
            kill(t, b);
            assert_eq!(t.zone(b), Zone::Graveyard(P1));
            // From a creature P0 controlled that P1 controls by now.
            let giant = t.battlefield(P0, "Hill Giant");
            hits(t, giant, c, 2);
            t.g.objects[giant.0 as usize].base_controller = P1;
            t.g.recompute();
            assert_eq!(t.obj_now(giant).controller, P1);
            kill(t, c);
            assert!(exiled(t, c), "a source you controlled");
            // Any creature: P0's own too. One not dealt damage isn't exiled.
            cast_resolve(t, P0, "Shock", &[obj(mine)]);
            kill(t, mine);
            assert!(exiled(t, mine));
            let garruk = loyal(t, P1);
            cast_resolve(t, P0, "Shock", &[obj(garruk)]);
            kill(t, garruk);
            assert_eq!(t.zone(garruk), Zone::Graveyard(P1), "not a creature");
            kill(t, d);
            assert_eq!(t.zone(d), Zone::Graveyard(P1));
            cast_resolve(t, P0, "Shock", &[obj(e)]);
            after_turn(t);
            kill(t, e);
            assert_eq!(t.zone(e), Zone::Graveyard(P1), "not this turn");
            // Once Etching of Kumano is gone, no longer.
            let f = t.battlefield(P1, "Wall of Stone");
            cast_resolve(t, P0, "Shock", &[obj(f)]);
            kill(t, etching);
            kill(t, f);
            assert_eq!(t.zone(f), Zone::Graveyard(P1));
        }),
        ("Samurai of the Pale Curtain", |t, n| {
            // "If a permanent would be put into a graveyard, exile it instead."
            cr!("614.1a", "614.6", "110.1");
            let sam = t.battlefield(P0, n);
            let giant = t.battlefield(P1, "Hill Giant");
            let axe = t.battlefield(P0, "Bonesplitter");
            let land = t.battlefield(P1, "Forest");
            kill(t, giant);
            kill(t, axe);
            t.g.sacrifice(land, P1);
            assert!([giant, axe, land].iter().all(|c| exiled(t, *c)));
            // Cards and spells that aren't permanents.
            let opt = cast_resolve(t, P0, "Opt", &[]);
            assert_eq!(t.zone(opt), Zone::Graveyard(P0));
            let card = t.hand(P1, "Hill Giant");
            t.g.discard(P1, card, None);
            assert_eq!(t.zone(card), Zone::Graveyard(P1));
            flash(t, P1);
            let spell = casts(t, P1, "Hill Giant", &[]);
            cast_resolve(t, P0, "Counterspell", &[obj(spell)]);
            assert_eq!(t.zone(spell), Zone::Graveyard(P1));
            // Itself, and then no longer.
            kill(t, sam);
            assert!(exiled(t, sam));
            let giant = t.battlefield(P1, "Hill Giant");
            kill(t, giant);
            assert_eq!(t.zone(giant), Zone::Graveyard(P1));
        }),
        ("Serra Paragon", |t, n| {
            // "Once during each of your turns, you may play a land from your graveyard or cast a
            // permanent spell with mana value 3 or less from your graveyard. If you do, it
            // gains 'When this permanent is put into a graveyard from the battlefield, exile it
            // and you gain 2 life.'"
            cr!("601.3", "305.1", "603.6c");
            let paragon = t.battlefield(P0, n);
            mana(t, P0, "GGGGGGGUUURRWWWW");
            let bears = t.graveyard(P0, "Trained Armodon");
            let ench = t.graveyard(P0, "Propaganda");
            let four = t.graveyard(P0, "Hill Giant");
            let opt = t.graveyard(P0, "Opt");
            let viper = t.graveyard(P0, "Ambush Viper");
            let lands = [t.graveyard(P0, "Forest"), t.graveyard(P0, "Island")];
            let theirs = t.graveyard(P1, "Trained Armodon");
            let can = |t: &mut TestGame, c: ObjectId| !ways(t, P0, c).is_empty();
            let land = |t: &mut TestGame, c: ObjectId| {
                t.g.recompute();
                t.g.turn.priority = Some(P0);
                t.g.legal_actions(P0)
                    .contains(&mtg_engine::decision::Action::PlayLand { card: c })
            };
            for (c, yes) in [
                (bears, true),
                (ench, true),
                (viper, true),
                (four, false),
                (opt, false),
                (theirs, false),
            ] {
                assert_eq!(can(t, c), yes, "{}", t.obj_now(c).chars.name);
            }
            assert!(land(t, lands[0]) && land(t, lands[1]));
            // Cast one: no other this turn, land or spell.
            let w = ways(t, P0, bears)[0].clone();
            t.cast(P0, bears).method(w).go();
            assert_eq!(t.g.max_mana_available(P0), 13, "for its mana cost");
            t.resolve_all();
            assert!(t.on_battlefield(bears));
            assert!(!can(t, ench) && !can(t, viper));
            assert!(!land(t, lands[0]) && !land(t, lands[1]));
            // A creature cast from hand doesn't gain the ability.
            let hand = cast_resolve(t, P0, "Trained Armodon", &[]);
            kill(t, hand);
            assert_eq!(t.zone(hand), Zone::Graveyard(P0));
            assert_eq!(t.life(P0), 20);
            // Not on P1's turn, though the Viper has flash.
            t.advance_to(P1, Step::Upkeep);
            assert!(!can(t, viper));
            // On P0's next turn, a land.
            t.advance_to(P0, Step::PrecombatMain);
            assert!(can(t, viper) && land(t, lands[0]));
            t.play_land(P0, lands[0])
                .expect("a land from the graveyard");
            assert!(t.on_battlefield(lands[0]));
            assert!(!can(t, viper) && !land(t, lands[1]));
            // The abilities stay without Serra Paragon.
            kill(t, paragon);
            kill(t, bears);
            assert!(exiled(t, bears));
            assert_eq!(lives(t, 2), [22, 20]);
            let forest = t.g.current(lands[0]);
            t.g.sacrifice(forest, P0);
            t.resolve_all();
            assert!(exiled(t, forest));
            assert_eq!(lives(t, 2), [24, 20]);
        }),
    ]);
}
