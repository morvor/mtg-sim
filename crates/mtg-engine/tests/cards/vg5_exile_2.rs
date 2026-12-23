//! verified-gap-5: spells that exile, part 2: zones and groups exiled at once, single
//! targets with a restriction or a rider, "exile, then return" and exile X targets.

#![allow(dead_code)]

use super::structure_activated_2::act;
use super::vg5_common::*;
use super::vg5_exile::*;
use mtg_engine::decision::{Action, Answer, Decision, SpecialAction};
use mtg_engine::events::MoveCause;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::{CardType, Color};
use mtg_engine::*;

/// The life totals of the first `n` players.
pub fn lives(t: &TestGame, n: usize) -> Vec<i32> {
    t.g.players[..n].iter().map(|p| p.life).collect()
}

/// It's P1's turn and `attackers` attack P0; stops in the declare attackers step.
pub fn p1_attacks(t: &mut TestGame, attackers: &[ObjectId]) {
    t.set_step(P1, Step::PrecombatMain);
    let a: Vec<_> = attackers.iter().map(|c| (*c, pl(P0))).collect();
    declare(t, &a);
    t.advance_to(P1, Step::DeclareAttackers);
    t.resolve_all();
}

#[test]
fn vg5_exiling_zones_and_groups() {
    cr!("701.13a", "608.2c");
    cases(&[
        ("Time Spiral", |t, n| {
            // "Exile Time Spiral. Each player shuffles their hand and graveyard into their
            // library, then draws seven cards. You untap up to six lands."
            cr!("701.24a", "121.1");
            ruling!(
                "Time Spiral",
                "You choose which lands to untap as the spell resolves"
            );
            let axe = t.battlefield(P0, "Bonesplitter");
            t.g.tap(axe);
            let spare = t.battlefield(P0, "Forest");
            t.g.tap(spare);
            let theirs = t.battlefield(P1, "Forest");
            t.g.tap(theirs);
            for _ in 0..3 {
                t.hand(P0, "Opt");
                t.graveyard(P1, "Opt");
            }
            t.hand(P1, "Opt");
            t.graveyard(P0, "Opt");
            let size = [t.library_size(P0), t.library_size(P1)];
            let spell = pay(t, P0, n);
            let mine = lands_of(t, P0);
            assert_eq!(mine.len(), 7);
            let up = [mine[1], mine[2], mine[3], mine[4], mine[5], theirs];
            t.answer_choose(P0, &up.map(obj));
            t.cast(P0, spell).go();
            t.resolve_all();
            assert!(exiled(t, spell));
            assert_eq!([t.hand_size(P0), t.hand_size(P1)], [7, 7]);
            assert_eq!([t.graveyard_size(P0), t.graveyard_size(P1)], [0, 0]);
            // Three cards in hand and one in the graveyard; one and three.
            assert_eq!(
                [t.library_size(P0), t.library_size(P1)],
                [size[0] + 4 - 7, size[1] + 4 - 7]
            );
            assert!(shuffled(t, P0) && shuffled(t, P1));
            assert_eq!(last_choice(t), (P0, 0, 6), "up to six");
            let o = last_offered(t);
            assert!(o.contains(&obj(theirs)) && !o.contains(&obj(axe)), "lands");
            assert!(up.iter().all(|l| !tapped(t, *l)));
            assert!(tapped(t, mine[0]) && tapped(t, mine[6]) && tapped(t, axe));
            // None.
            let mut t = TestGame::new(2);
            t.answer_choose(P0, &[]);
            cast_resolve(&mut t, P0, n, &[]);
            assert!(lands_of(&t, P0).iter().all(|l| tapped(&t, *l)));
        }),
        ("Paradigm Shift", |t, n| {
            // "Exile all cards from your library. Then shuffle your graveyard into your
            // library."
            cr!("701.24a", "608.2n");
            ruling!(
                "Paradigm Shift",
                "it won’t be shuffled into your library as part of its own effect"
            );
            let lib = t.g.player(P0).library.clone();
            let cards = [t.graveyard(P0, "Opt"), t.graveyard(P0, "Hill Giant")];
            let theirs = t.graveyard(P1, "Opt");
            let hand = t.hand(P0, "Opt");
            let size = t.library_size(P1);
            let spell = cast_resolve(t, P0, n, &[]);
            assert_eq!(lib.len(), 30);
            assert!(lib.iter().all(|c| exiled(t, *c)));
            assert_eq!(t.library_size(P0), 2);
            assert!(cards.iter().all(|c| t.zone(*c) == Zone::Library(P0)));
            assert!(shuffled(t, P0) && !shuffled(t, P1));
            assert_eq!(gy(t, P0), vec![t.g.current(spell)], "put there last");
            assert_eq!(t.zone(theirs), Zone::Graveyard(P1));
            assert_eq!(t.library_size(P1), size);
            assert_eq!(t.zone(hand), Zone::Hand(P0));
        }),
        ("Honor the Fallen", |t, n| {
            // "Exile all creature cards from all graveyards. You gain 1 life for each card
            // exiled this way."
            cr!("119.3");
            let gone = [
                t.graveyard(P0, "Hill Giant"),
                t.graveyard(P1, "Hill Giant"),
                t.graveyard(P1, "Darksteel Myr"),
            ];
            let stay = [t.graveyard(P0, "Bonesplitter"), t.graveyard(P1, "Opt")];
            let alive = t.battlefield(P1, "Hill Giant");
            let spell = cast_resolve(t, P0, n, &[]);
            assert!(gone.iter().all(|c| exiled(t, *c)));
            assert_eq!(t.zone(stay[0]), Zone::Graveyard(P0));
            assert_eq!(t.zone(stay[1]), Zone::Graveyard(P1));
            assert!(t.on_battlefield(alive));
            assert_eq!(lives(t, 2), [23, 20], "one for each");
            assert_eq!(t.zone(spell), Zone::Graveyard(P0));
            // Nothing exiled, nothing gained.
            cast_resolve(t, P0, n, &[]);
            assert_eq!(lives(t, 2), [23, 20]);
        }),
        ("Crypt Incursion", |t, n| {
            // "Exile all creature cards from target player's graveyard. You gain 3 life for
            // each card exiled this way."
            cr!("119.3", "115.1");
            let gone = [
                t.graveyard(P1, "Hill Giant"),
                t.graveyard(P1, "Darksteel Myr"),
            ];
            let stay = t.graveyard(P1, "Bonesplitter");
            let mine = t.graveyard(P0, "Hill Giant");
            cast_resolve(t, P0, n, &[pl(P1)]);
            offers(t, &[pl(P0), pl(P1)], &[obj(mine)]);
            assert!(gone.iter().all(|c| exiled(t, *c)));
            assert_eq!(t.zone(stay), Zone::Graveyard(P1));
            assert_eq!(t.zone(mine), Zone::Graveyard(P0));
            assert_eq!(lives(t, 2), [26, 20], "three for each");
            // Its controller gains the life whoever the target is.
            cast_resolve(t, P0, n, &[pl(P0)]);
            assert!(exiled(t, mine));
            assert_eq!(lives(t, 2), [29, 20]);
        }),
        ("Overwrite the Multiverse", |t, n| {
            // "Exile all creatures. Empower Jace X, where X is the number of creatures exiled
            // this way."
            cr!("701.71a", "704.5i");
            let cs = [
                t.battlefield(P0, "Hill Giant"),
                t.battlefield(P1, "Hill Giant"),
                t.battlefield(P1, "Darksteel Myr"),
            ];
            cast_resolve(t, P1, "Raise the Alarm", &[]);
            let axe = t.battlefield(P1, "Bonesplitter");
            let card = t.graveyard(P1, "Hill Giant");
            cast_resolve(t, P0, n, &[]);
            assert!(cs.iter().all(|c| exiled(t, *c)));
            assert_eq!(all_tokens(t, P1), vec![]);
            assert!(t.on_battlefield(axe));
            assert_eq!(t.zone(card), Zone::Graveyard(P1));
            let jace = assert_tokens(
                t,
                P0,
                1,
                "Jace",
                None,
                &[Color::Blue],
                CardType::Planeswalker,
            )[0];
            assert_eq!(t.counters(jace, "loyalty"), 5, "three cards and two tokens");
            // "[−1]: Surveil 1" and "[−3]: Draw a card."
            let hand = t.hand_size(P0);
            assert_eq!(activated(t, jace), 2);
            act(t, P0, jace, "draw a card", &[]).unwrap();
            t.resolve_all();
            assert_eq!(t.hand_size(P0), hand + 1);
            assert_eq!(t.counters(jace, "loyalty"), 2);
            t.advance_to(P1, Step::Upkeep);
            t.advance_to(P0, Step::PrecombatMain);
            act(t, P0, jace, "surveil 1", &[]).unwrap();
            t.resolve_all();
            assert_eq!(surveils(t), vec![1]);
            assert_eq!(t.counters(jace, "loyalty"), 1);
            // The same Jace gets the counters of the next one; with no creature, a new Jace
            // has no loyalty and is put into the graveyard.
            t.battlefield(P1, "Hill Giant");
            cast_resolve(t, P0, n, &[]);
            assert_eq!(tokens(t, P0, "Jace"), vec![jace]);
            assert_eq!(t.counters(jace, "loyalty"), 2);
            let mut t = TestGame::new(2);
            cast_resolve(&mut t, P0, n, &[]);
            assert_eq!(all_tokens(&t, P0), vec![]);
        }),
        ("Sunfall", |t, n| {
            // "Exile all creatures. Incubate X, where X is the number of creatures exiled this
            // way."
            cr!("701.53a", "111.10i");
            let cs = [
                t.battlefield(P0, "Hill Giant"),
                t.battlefield(P1, "Hill Giant"),
                t.battlefield(P1, "Darksteel Myr"),
            ];
            let axe = t.battlefield(P1, "Bonesplitter");
            cast_resolve(t, P0, n, &[]);
            assert!(cs.iter().all(|c| exiled(t, *c)));
            assert!(t.on_battlefield(axe));
            assert_eq!(all_tokens(t, P1), vec![]);
            let inc = assert_tokens(t, P0, 1, "Incubator", None, &[], CardType::Artifact)[0];
            assert!(!is_a(t, inc, CardType::Creature));
            assert_eq!(t.counters(inc, "+1/+1"), 3);
            mana(t, P0, "CC");
            act(t, P0, inc, "transform", &[]).unwrap();
            t.resolve_all();
            assert_eq!(pt(t, inc), (3, 3), "0/0 with three counters");
            assert!(is_a(t, inc, CardType::Creature) && is_a(t, inc, CardType::Artifact));
            assert!(t.obj_now(inc).chars.has_subtype("Phyrexian"));
            // None exiled.
            ruling!("Sunfall", "you'll incubate 0, creating an Incubator token");
            let mut t = TestGame::new(2);
            cast_resolve(&mut t, P0, n, &[]);
            let inc = assert_tokens(&t, P0, 1, "Incubator", None, &[], CardType::Artifact)[0];
            assert_eq!(t.counters(inc, "+1/+1"), 0);
        }),
        ("Calamity's Wake", |t, n| {
            // "Exile all graveyards. Players can't cast noncreature spells this turn. Exile
            // Calamity's Wake."
            cr!("611.2c", "601.3", "611.2a");
            let gone = [
                t.graveyard(P0, "Hill Giant"),
                t.graveyard(P0, "Opt"),
                t.graveyard(P1, "Bonesplitter"),
            ];
            for p in [P0, P1] {
                flash(t, p);
                mana(t, p, "RRCCCU");
            }
            let opts = [t.hand(P0, "Opt"), t.hand(P1, "Opt")];
            let giants = [t.hand(P0, "Hill Giant"), t.hand(P1, "Hill Giant")];
            assert_eq!(ways(t, P0, opts[0]).len(), 1);
            assert_eq!(ways(t, P1, opts[1]).len(), 1);
            let spell = cast_resolve(t, P0, n, &[]);
            assert!(gone.iter().all(|c| exiled(t, *c)));
            assert!(exiled(t, spell), "itself");
            assert_eq!([t.graveyard_size(P0), t.graveyard_size(P1)], [0, 0]);
            for (i, p) in [P0, P1].into_iter().enumerate() {
                assert_eq!(ways(t, p, opts[i]), vec![], "a noncreature spell");
                assert!(t.cast(p, opts[i]).try_go().is_err());
                assert_eq!(ways(t, p, giants[i]).len(), 1, "a creature spell");
            }
            after_turn(t);
            assert_eq!(ways(t, P0, opts[0]).len(), 1, "this turn only");
            assert_eq!(ways(t, P1, opts[1]).len(), 1);
        }),
    ]);
}

#[test]
fn vg5_exile_a_target_with_a_restriction_or_a_rider() {
    cr!("701.13a", "115.1");
    cases(&[
        ("Structural Distortion", |t, n| {
            // "Exile target artifact or land. Structural Distortion deals 2 damage to that
            // permanent's controller."
            cr!("120.3a");
            // P1 controls it and P0 owns it.
            let axe = t.battlefield(P1, "Bonesplitter");
            owned_by(t, axe, P0);
            let land = t.battlefield(P1, "Forest");
            let mine = t.battlefield(P0, "Bonesplitter");
            let myr = t.battlefield(P1, "Darksteel Myr");
            let giant = t.battlefield(P1, "Hill Giant");
            let ench = t.battlefield(P1, "Glorious Anthem");
            cast_resolve(t, P0, n, &[obj(axe)]);
            offers(
                t,
                &[obj(axe), obj(land), obj(mine), obj(myr)],
                &[obj(giant), obj(ench), pl(P1)],
            );
            assert!(exiled(t, axe));
            assert_eq!(lives(t, 2), [20, 18], "its controller");
            assert_eq!(dealt(t, n), [(pl(P1), 2)], "it's damage");
            cast_resolve(t, P0, n, &[obj(land)]);
            assert!(exiled(t, land));
            assert_eq!(lives(t, 2), [20, 16]);
            cast_resolve(t, P0, n, &[obj(mine)]);
            assert_eq!(lives(t, 2), [18, 16], "whoever that is");
        }),
        ("Soul Nova", |t, n| {
            // "Exile target attacking creature and all Equipment attached to it."
            cr!("508.1k", "704.5m");
            let a = t.battlefield(P1, "Hill Giant");
            let b = t.battlefield(P1, "Hill Giant");
            let home = t.battlefield(P1, "Hill Giant");
            let mut put = |p: PlayerId, name: &str, to: ObjectId| {
                let e = t.battlefield(p, name);
                assert!(t.g.attach(e, obj(to)));
                e
            };
            let on_a = [put(P1, "Bonesplitter", a), put(P0, "Bonesplitter", a)];
            let aura = put(P1, "Holy Strength", a);
            let on_b = put(P1, "Bonesplitter", b);
            let on_home = put(P1, "Bonesplitter", home);
            let loose = t.battlefield(P1, "Bonesplitter");
            p1_attacks(t, &[a, b]);
            cast_resolve(t, P0, n, &[obj(a)]);
            offers(t, &[obj(a), obj(b)], &[obj(home), obj(on_a[0])]);
            assert!(exiled(t, a));
            assert!(on_a.iter().all(|e| exiled(t, *e)), "whoever controls it");
            assert_eq!(t.zone(aura), Zone::Graveyard(P1), "an Aura isn't Equipment");
            for e in [b, home, on_b, on_home, loose] {
                assert!(t.on_battlefield(e));
            }
        }),
        ("Unified Strike", |t, n| {
            // "Exile target attacking creature if its power is less than or equal to the
            // number of Soldiers on the battlefield."
            cr!("608.2h");
            let two = t.battlefield(P1, "Grizzly Bears");
            let three = t.battlefield(P1, "Hill Giant");
            let home = t.battlefield(P1, "Elite Vanguard");
            t.battlefield(P0, "Elite Vanguard");
            t.graveyard(P0, "Elite Vanguard");
            p1_attacks(t, &[two, three]);
            // Two Soldiers.
            cast_resolve(t, P0, n, &[obj(three)]);
            offers(t, &[obj(two), obj(three)], &[obj(home)]);
            assert!(t.on_battlefield(three), "power 3");
            cast_resolve(t, P0, n, &[obj(two)]);
            assert!(exiled(t, two), "power 2");
            // They're counted as it resolves.
            casts(t, P0, n, &[obj(three)]);
            cast_resolve(t, P0, "Raise the Alarm", &[]);
            assert!(exiled(t, three), "four Soldiers");
        }),
        ("Rise of Extus", |t, n| {
            // "Exile target creature. Exile up to one target instant or sorcery card from a
            // graveyard. Learn."
            cr!("701.48a", "115.6");
            ruling!(
                "Rise of Extus",
                "If instructed to learn, you may do nothing"
            );
            let giant = t.battlefield(P1, "Hill Giant");
            let mine = t.battlefield(P0, "Hill Giant");
            let axe = t.battlefield(P1, "Bonesplitter");
            let opt = t.graveyard(P1, "Opt");
            let sorcery = t.graveyard(P0, "Divination");
            let art = t.graveyard(P1, "Bonesplitter");
            cast_resolve(t, P0, n, &[obj(giant), obj(opt)]);
            let ts = target_choices(t, P0);
            assert_eq!(ts.len(), 2);
            assert!(ts[0].contains(&obj(giant)) && ts[0].contains(&obj(mine)));
            assert!(!ts[0].contains(&obj(axe)));
            offers(t, &[obj(opt), obj(sorcery)], &[obj(art)]);
            assert_eq!(target_bounds(t), (0, 1), "up to one");
            assert!(exiled(t, giant) && exiled(t, opt));
            assert!(t.on_battlefield(mine));
            assert_eq!(t.zone(sorcery), Zone::Graveyard(P0));
            assert_eq!(t.hand_size(P0), 0, "nothing to learn with");
            // No card; learning by discarding a card to draw one, then doing nothing.
            for learn in [true, false] {
                let giant = t.battlefield(P1, "Hill Giant");
                let c = pay(t, P0, n);
                let card = t.hand(P0, "Opt");
                let lib = t.library_size(P0);
                t.cast(P0, c).target(giant).targets(&[]).go();
                let i = usize::from(learn);
                t.answer(P0, DecisionKind::Option, Answer::Index(i));
                t.resolve_all();
                t.clear_answers();
                assert!(exiled(t, giant));
                assert_eq!(t.zone(sorcery), Zone::Graveyard(P0));
                assert_eq!(t.zone(card) == Zone::Graveyard(P0), learn);
                assert_eq!(t.library_size(P0), lib - usize::from(learn));
                for h in hand_ids(t, P0) {
                    t.g.move_object(h, Zone::Exile, MoveCause::Effect, None);
                }
            }
        }),
        ("Extended Absence", |t, n| {
            // "Exile target creature or planeswalker. Extended Absence deals 1 damage to each
            // opponent and you gain 1 life."
            cr!("120.3a", "119.3");
            *t = TestGame::new(3);
            let giant = t.battlefield(P1, "Hill Giant");
            let jace = t.battlefield(P1, "Jace Beleren");
            let mine = t.battlefield(P0, "Hill Giant");
            let axe = t.battlefield(P1, "Bonesplitter");
            cast_resolve(t, P0, n, &[obj(giant)]);
            offers(t, &[obj(giant), obj(jace), obj(mine)], &[obj(axe), pl(P1)]);
            assert!(exiled(t, giant) && t.on_battlefield(jace));
            assert_eq!(lives(t, 3), [21, 19, 19]);
            assert_eq!(dealt(t, n), [(pl(P1), 1), (pl(P2), 1)], "it's damage");
            cast_resolve(t, P0, n, &[obj(jace)]);
            assert!(exiled(t, jace));
            assert_eq!(lives(t, 3), [22, 18, 18]);
        }),
        ("Vindictive Triumph", |t, n| {
            // "Exile target creature or planeswalker. If that permanent's mana value was 3 or
            // less, return it to the battlefield tapped under your control. Exile it at the
            // beginning of the next end step."
            cr!("608.2h", "603.7a", "603.7c", "110.2");
            let three = t.battlefield(P1, "Trained Armodon");
            let four = t.battlefield(P1, "Hill Giant");
            let jace = t.battlefield(P1, "Jace Beleren");
            t.g.add_counters(obj(jace), "loyalty", 4, None);
            let axe = t.battlefield(P1, "Bonesplitter");
            cast_resolve(t, P0, n, &[obj(three)]);
            offers(t, &[obj(three), obj(four), obj(jace)], &[obj(axe)]);
            assert!(t.on_battlefield(three), "mana value 3");
            assert_ne!(t.g.current(three), three);
            assert_eq!(t.obj_now(three).controller, P0);
            assert_eq!(t.obj_now(three).owner, P1);
            assert!(tapped(t, three));
            cast_resolve(t, P0, n, &[obj(four)]);
            assert!(exiled(t, four), "mana value 4 stays there");
            cast_resolve(t, P0, n, &[obj(jace)]);
            assert_eq!(t.obj_now(jace).controller, P0);
            assert!(t.on_battlefield(jace) && tapped(t, jace));
            assert_eq!(t.counters(jace, "loyalty"), 3, "a new object");
            t.advance_to(P0, Step::PostcombatMain);
            assert!(t.on_battlefield(three) && t.on_battlefield(jace));
            p0_end(t);
            assert!(exiled(t, three) && exiled(t, jace));
            // Once it has left and come back, it's another object and stays.
            let mut t = TestGame::new(2);
            let three = t.battlefield(P1, "Trained Armodon");
            cast_resolve(&mut t, P0, n, &[obj(three)]);
            let now = t.g.current(three);
            for z in [Zone::Exile, Zone::Battlefield] {
                let now = t.g.current(now);
                t.g.move_object(now, z, MoveCause::Effect, None);
            }
            p0_end(&mut t);
            assert!(t.on_battlefield(now));
        }),
        ("Refute Destiny", |t, n| {
            // "Exile target creature or planeswalker that's green or blue. Surveil 1."
            cr!("701.25a", "105.2");
            let green = t.battlefield(P1, "Trained Armodon");
            let blue = t.battlefield(P0, "Air Elemental");
            let red = t.battlefield(P1, "Hill Giant");
            let jace = t.battlefield(P1, "Jace Beleren");
            let garruk = t.battlefield(P1, "Garruk Wildspeaker");
            let chandra = t.battlefield(P1, "Chandra, Torch of Defiance");
            let ench = t.battlefield(P1, "Propaganda");
            let first = top(t, P0);
            t.answer(
                P0,
                DecisionKind::Surveil,
                Answer::Split(vec![], vec![first]),
            );
            cast_resolve(t, P0, n, &[obj(green)]);
            offers(
                t,
                &[obj(green), obj(blue), obj(jace), obj(garruk)],
                &[obj(red), obj(chandra), obj(ench)],
            );
            assert!(exiled(t, green));
            assert_eq!(surveils(t), vec![1]);
            assert_eq!(t.zone(first), Zone::Graveyard(P0));
            cast_resolve(t, P0, n, &[obj(jace)]);
            assert!(exiled(t, jace));
        }),
        ("Blazing Hope", |t, n| {
            // "Exile target creature with power greater than or equal to your life total."
            cr!("608.2b", "601.2c");
            t.g.players[0].life = 4;
            t.g.players[1].life = 1;
            let four = t.battlefield(P1, "Serra Angel");
            let six = t.battlefield(P0, "Colossal Dreadmaw");
            let three = t.battlefield(P1, "Hill Giant");
            let axe = t.battlefield(P1, "Bonesplitter");
            cast_resolve(t, P0, n, &[obj(four)]);
            offers(t, &[obj(four), obj(six)], &[obj(three), obj(axe)]);
            assert!(exiled(t, four));
            // P0's life total grows past its power in response: an illegal target.
            casts(t, P0, n, &[obj(six)]);
            t.g.players[0].life = 7;
            t.resolve_all();
            assert!(t.on_battlefield(six));
        }),
        ("Psionic Ritual", |t, n| {
            // "Replicate—Tap an untapped Horror you control. Exile target instant or sorcery
            // card from a graveyard and copy it. You may cast the copy without paying its
            // mana cost. Exile Psionic Ritual."
            cr!("707.12", "118.9", "707.10a", "702.56a");
            let bolt = t.graveyard(P1, "Lightning Bolt");
            let sorcery = t.graveyard(P0, "Divination");
            let creature = t.graveyard(P1, "Hill Giant");
            let c = pay(t, P0, n);
            t.cast(P0, c).target(bolt).go();
            offers(t, &[obj(bolt), obj(sorcery)], &[obj(creature)]);
            assert_eq!(t.g.max_mana_available(P0), 0, "the copy is free");
            t.answer_yes(P0, true);
            t.answer_targets(P0, &[pl(P1)]);
            t.resolve();
            assert_eq!(t.stack_len(), 1, "the copy was cast");
            t.resolve_all();
            assert_eq!(lives(t, 2), [20, 17]);
            assert!(exiled(t, bolt), "the card itself");
            assert_eq!(t.g.find_in_zone(Zone::Exile, "Lightning Bolt").len(), 1);
            assert_eq!([t.graveyard_size(P0), t.graveyard_size(P1)], [1, 1]);
            assert!(exiled(t, c), "itself");
            // Not casting it.
            t.clear_answers();
            let bolt = t.graveyard(P1, "Lightning Bolt");
            let c = pay(t, P0, n);
            t.cast(P0, c).target(bolt).go();
            let asked = yes_nos(t, P0);
            t.answer_yes(P0, false);
            t.resolve_all();
            assert_eq!(yes_nos(t, P0), asked + 1);
            assert_eq!(lives(t, 2), [20, 17]);
            assert!(exiled(t, bolt) && exiled(t, c));
            assert_eq!(t.g.find_in_zone(Zone::Exile, "Lightning Bolt").len(), 2);
            // Replicated by tapping a Horror: the copy exiles and copies Divination, and the
            // spell another Lightning Bolt.
            let horror = t.battlefield(P0, "Guiltfeeder");
            let giant = t.battlefield(P0, "Hill Giant");
            let bolt = t.graveyard(P1, "Lightning Bolt");
            let c = pay(t, P0, n);
            t.answer(P0, DecisionKind::OptionalCost, Answer::Number(1));
            t.cast(P0, c).target(bolt).go();
            assert!(tapped(t, horror) && !tapped(t, giant), "a Horror");
            t.settle();
            assert_eq!(t.stack_len(), 2, "the spell and replicate's trigger");
            t.answer_yes(P0, true);
            t.answer_targets(P0, &[obj(sorcery)]);
            t.resolve();
            assert_eq!(t.stack_len(), 2, "the spell and a copy of it");
            t.clear_answers();
            let hand = t.hand_size(P0);
            t.answer_yes(P0, true);
            t.resolve();
            assert!(exiled(t, sorcery) && !exiled(t, bolt));
            t.resolve();
            assert_eq!(t.hand_size(P0), hand + 2, "Divination's copy");
            t.answer_yes(P0, true);
            t.answer_targets(P0, &[pl(P1)]);
            t.resolve_all();
            assert_eq!(lives(t, 2), [20, 14]);
            assert!(exiled(t, bolt) && exiled(t, c));
            assert_eq!(t.g.find_in_zone(Zone::Exile, n).len(), 3, "no copy stays");
        }),
    ]);
}

#[test]
fn vg5_exile_and_return() {
    cr!("701.13a", "400.7", "110.2");
    cases(&[
        ("Skycoach Conductor // All Aboard", |t, n| {
            // "Exile target non-Pilot creature you control, then return that card to the
            // battlefield under its owner's control."
            cr!("723.3a", "723.3c");
            ruling!(
                "Skycoach Conductor // All Aboard",
                "Equipment attached to the exiled creature will become unattached and remain on the battlefield"
            );
            let bird = t.enter(P0, n);
            let bird = t.g.current(bird);
            let copy = t.obj_now(bird).prepared.expect("enters prepared");
            assert!(exiled(t, copy));
            let giant = t.battlefield(P0, "Hill Giant");
            t.g.tap(giant);
            t.g.add_counters(obj(giant), "+1/+1", 1, None);
            let axe = on(t, "Bonesplitter", giant);
            let aura = on(t, "Holy Strength", giant);
            let theirs = t.battlefield(P1, "Hill Giant");
            // P0 controls it and P1 owns it.
            let stolen = t.battlefield(P0, "Trained Armodon");
            owned_by(t, stolen, P1);
            let copter = t.battlefield(P0, "Smuggler's Copter");
            assert_eq!(ways(t, P0, copy), vec![], "it costs {{U}}");
            mana(t, P0, "U");
            t.cast(P0, copy).target(giant).go();
            assert!(t.obj_now(bird).prepared.is_none(), "unprepared");
            t.resolve_all();
            offers(
                t,
                &[obj(giant), obj(stolen)],
                &[obj(bird), obj(theirs), obj(copter)],
            );
            assert!(blinked(t, giant) && t.on_battlefield(giant) && !tapped(t, giant));
            assert_eq!(pt(t, giant), (3, 3), "a new object without counters");
            assert!(t.on_battlefield(axe) && t.obj_now(axe).attached_to.is_none());
            assert_eq!(t.zone(aura), Zone::Graveyard(P0));
            // The other one returns to its owner.
            let bird = t.enter(P0, n);
            let copy = t.obj_now(bird).prepared.expect("enters prepared");
            mana(t, P0, "U");
            t.cast(P0, copy).target(stolen).go();
            t.resolve_all();
            assert!(blinked(t, stolen) && t.on_battlefield(stolen));
            assert_eq!(t.obj_now(stolen).controller, P1);
        }),
        ("Twining Twins // Swift Spiral", |t, n| {
            // "Exile target nontoken creature. Return it to the battlefield under its owner's
            // control at the beginning of the next end step."
            cr!("603.7a", "716.3d");
            cast_resolve(t, P1, "Raise the Alarm", &[]);
            let token = all_tokens(t, P1)[0];
            let theirs = t.battlefield(P1, "Hill Giant");
            let axe = t.battlefield(P1, "Bonesplitter");
            // P0 controls it, P1 owns it.
            let stolen = t.battlefield(P0, "Hill Giant");
            owned_by(t, stolen, P1);
            t.g.tap(stolen);
            mana(t, P0, "WC");
            let c = t.hand(P0, n);
            t.cast(P0, c)
                .method(CastMethod::Half(1))
                .target(stolen)
                .go();
            offers(t, &[obj(theirs), obj(stolen)], &[obj(token), obj(axe)]);
            t.resolve_all();
            assert!(exiled(t, stolen));
            assert!(exiled(t, c), "on an adventure");
            t.advance_to(P0, Step::PostcombatMain);
            assert!(exiled(t, stolen), "not before the end step");
            p0_end(t);
            assert!(t.on_battlefield(stolen) && !tapped(t, stolen));
            assert_eq!(t.obj_now(stolen).controller, P1, "its owner");
            assert!(t.on_battlefield(theirs) && exiled(t, c));
        }),
        ("Explosive Getaway", |t, n| {
            // "Exile up to one target artifact or creature. Return it to the battlefield under
            // its owner's control at the beginning of the next end step. Explosive Getaway
            // deals 4 damage to each creature."
            cr!("603.7a", "115.6", "120.3e");
            // P0 controls it, P1 owns it.
            let small = t.battlefield(P0, "Hill Giant");
            owned_by(t, small, P1);
            t.g.tap(small);
            let axe = t.battlefield(P0, "Bonesplitter");
            let mine = t.battlefield(P0, "Colossal Dreadmaw");
            let big = t.battlefield(P1, "Colossal Dreadmaw");
            let angel = t.battlefield(P1, "Serra Angel");
            let ench = t.battlefield(P1, "Propaganda");
            let jace = t.battlefield(P1, "Jace Beleren");
            cast_resolve(t, P0, n, &[obj(small)]);
            offers(
                t,
                &[obj(small), obj(axe), obj(mine), obj(big)],
                &[obj(ench), obj(jace), pl(P1)],
            );
            assert_eq!(target_bounds(t), (0, 1), "up to one");
            assert!(exiled(t, small));
            assert_eq!((damage(t, mine), damage(t, big)), (4, 4));
            assert_eq!(t.counters(jace, "loyalty"), 3, "not a creature");
            assert_eq!(t.zone(angel), Zone::Graveyard(P1));
            assert_eq!(lives(t, 2), [20, 20]);
            t.advance_to(P0, Step::PostcombatMain);
            assert!(exiled(t, small), "not before the end step");
            p0_end(t);
            assert!(t.on_battlefield(small), "it wasn't dealt the damage");
            assert_eq!(t.obj_now(small).controller, P1, "its owner");
            assert!(!tapped(t, small), "a new object");
            // An artifact, then no target.
            let mut t = TestGame::new(2);
            let axe = t.battlefield(P0, "Bonesplitter");
            cast_resolve(&mut t, P0, n, &[obj(axe)]);
            assert!(exiled(&t, axe));
            p0_end(&mut t);
            assert!(t.on_battlefield(axe));
            let mut t = TestGame::new(2);
            let axe = t.battlefield(P0, "Bonesplitter");
            let giant = t.battlefield(P0, "Hill Giant");
            let c = pay(&mut t, P0, n);
            t.cast(P0, c).targets(&[]).go();
            t.resolve_all();
            assert!(t.on_battlefield(axe));
            assert_eq!(t.zone(giant), Zone::Graveyard(P0));
        }),
    ]);
}

/// The greatest X P0 was last offered.
fn x_offered(t: &TestGame) -> i64 {
    t.asked()
        .into_iter()
        .rev()
        .find_map(|(p, d)| match d {
            Decision::ChooseX { max, .. } if p == P0 => Some(max),
            _ => None,
        })
        .expect("no X was asked")
}

#[test]
fn vg5_exile_several_targets() {
    cr!("701.13a", "601.2c");
    cases(&[
        ("Vengeful Dreams", |t, n| {
            // "As an additional cost to cast this spell, discard X cards. Exile X target
            // attacking creatures."
            cr!("601.2b", "107.3a", "118.8");
            let a = [(); 3].map(|_| t.battlefield(P1, "Hill Giant"));
            let home = t.battlefield(P1, "Hill Giant");
            p1_attacks(t, &a);
            let hand = [t.hand(P0, "Opt"), t.hand(P0, "Divination")];
            let c = pay(t, P0, n);
            t.answer_choose(P0, &hand.map(obj));
            t.cast(P0, c).x(2).targets(&[obj(a[0]), obj(a[2])]).go();
            assert_eq!(x_offered(t), 2, "two other cards in hand");
            assert_eq!(target_bounds(t), (2, 2), "X targets");
            offers(t, &a.map(obj), &[obj(home)]);
            assert!(hand.iter().all(|h| t.zone(*h) == Zone::Graveyard(P0)));
            t.resolve_all();
            assert!(exiled(t, a[0]) && exiled(t, a[2]));
            assert!(t.on_battlefield(a[1]) && t.on_battlefield(home));
            assert_eq!(t.zone(c), Zone::Graveyard(P0));
        }),
        ("Rats' Feast", |t, n| {
            // "Exile X target cards from a single graveyard."
            let mine = [t.graveyard(P0, "Opt"), t.graveyard(P0, "Hill Giant")];
            let theirs = [
                t.graveyard(P1, "Forest"),
                t.graveyard(P1, "Hill Giant"),
                t.graveyard(P1, "Bonesplitter"),
            ];
            let c = pay(t, P0, n);
            mana(t, P0, "CC");
            t.cast(P0, c)
                .x(2)
                .targets(&[obj(theirs[0]), obj(theirs[2])])
                .go();
            assert_eq!(target_bounds(t), (2, 2), "X targets");
            offers(
                t,
                &[obj(mine[0]), obj(mine[1]), obj(theirs[0]), obj(theirs[1])],
                &[obj(c)],
            );
            t.resolve_all();
            assert!(exiled(t, theirs[0]) && exiled(t, theirs[2]));
            assert_eq!(t.zone(theirs[1]), Zone::Graveyard(P1));
            assert!(mine.iter().all(|x| t.zone(*x) == Zone::Graveyard(P0)));
            // Not one from each graveyard: that answer isn't accepted.
            let mut t = TestGame::new(2);
            let mine = [t.graveyard(P0, "Opt"), t.graveyard(P0, "Hill Giant")];
            let theirs = [t.graveyard(P1, "Forest"), t.graveyard(P1, "Hill Giant")];
            let c = pay(&mut t, P0, n);
            mana(&mut t, P0, "CC");
            t.cast(P0, c)
                .x(2)
                .targets(&[obj(mine[0]), obj(theirs[0])])
                .go();
            t.resolve_all();
            let gone = |v: &[ObjectId]| v.iter().filter(|x| exiled(&t, **x)).count();
            let mut n = [gone(&mine), gone(&theirs)];
            n.sort();
            assert_eq!(n, [0, 2], "two from one graveyard");
        }),
        ("Unexplained Absence", |t, n| {
            // "For each player, exile up to one target nonland permanent that player controls.
            // For each permanent exiled this way, its controller cloaks the top card of their
            // library."
            cr!("701.58a", "115.6", "702.21a");
            *t = TestGame::new(3);
            let a = t.battlefield(P0, "Bonesplitter");
            let land = t.battlefield(P1, "Forest");
            // P1 controls it, P2 owns it.
            let b = t.battlefield(P1, "Hill Giant");
            owned_by(t, b, P2);
            let b2 = t.battlefield(P1, "Jace Beleren");
            let d = t.battlefield(P2, "Hill Giant");
            let tops = [
                t.library_top(P0, "Opt"),
                t.library_top(P1, "Hill Giant"),
                t.library_top(P2, "Opt"),
            ];
            let c = pay(t, P0, n);
            // Nothing of P2's.
            t.cast(P0, c).target(a).target(b).targets(&[]).go();
            let ts = target_choices(t, P0);
            assert_eq!(ts.len(), 3, "one choice for each player");
            assert_eq!(target_bounds(t), (0, 1), "up to one");
            assert!(ts[0].contains(&obj(a)) && !ts[0].contains(&obj(b)));
            assert_eq!(ts[1], vec![obj(b), obj(b2)], "not the {land:?}");
            assert_eq!(ts[2], vec![obj(d)]);
            t.resolve_all();
            assert!(exiled(t, a) && exiled(t, b));
            assert!(t.on_battlefield(b2) && t.on_battlefield(d));
            // Their controllers cloak: P0 and P1, not P2.
            assert_eq!(top(t, P2), tops[2]);
            for (p, c) in [(P0, tops[0]), (P1, tops[1])] {
                assert!(t.on_battlefield(c));
                assert_eq!(t.obj_now(c).controller, p);
                assert!(t.obj_now(c).face_down);
                assert_eq!(pt(t, c), (2, 2));
                assert!(kw(t, c, KeywordKind::Ward));
                assert_eq!(t.obj_now(c).chars.name.as_str(), "");
            }
            // Ward {2}: P1's Shock is countered unless P1 pays.
            for (m, dies) in [("", false), ("CC", true)] {
                let at = obj(t.g.current(tops[0]));
                casts(t, P1, "Shock", &[at]);
                tap_out(t, P1);
                mana(t, P1, m);
                t.answer_yes(P1, true);
                t.resolve_all();
                t.clear_answers();
                assert_eq!(!t.on_battlefield(tops[0]), dies, "{m:?}");
                if !dies {
                    assert_eq!(damage(t, tops[0]), 0);
                }
            }
            tap_out(t, P1);
            assert_eq!(t.zone(tops[0]), Zone::Graveyard(P0));
            // P1's is a creature card, turned face up for its mana cost; P0's isn't.
            let up = |t: &mut TestGame, p: PlayerId, c: ObjectId| {
                let obj = t.g.current(c);
                t.g.turn.priority = Some(p);
                t.g.legal_actions(p)
                    .contains(&Action::Special(SpecialAction::TurnFaceUp { obj }))
            };
            assert!(!up(t, P1, tops[1]));
            mana(t, P1, "RCC");
            assert!(!up(t, P1, tops[1]), "three mana");
            mana(t, P1, "C");
            assert!(up(t, P1, tops[1]), "{{3}}{{R}}");
            // An instant card isn't.
            let mut t = TestGame::new(2);
            let axe = t.battlefield(P0, "Bonesplitter");
            let opt = t.library_top(P0, "Opt");
            cast_resolve(&mut t, P0, n, &[obj(axe)]);
            mana(&mut t, P0, "UUUUU");
            assert!(t.on_battlefield(opt) && t.obj_now(opt).face_down);
            assert!(!up(&mut t, P0, opt));
        }),
        ("False Memories", |t, n| {
            // "Mill seven cards. At the beginning of the next end step, exile seven cards from
            // your graveyard."
            cr!("701.17a", "603.7a", "608.2d");
            let old = [t.graveyard(P0, "Opt"), t.graveyard(P0, "Hill Giant")];
            let theirs = t.graveyard(P1, "Opt");
            let lib = t.library_size(P0);
            let milled: Vec<_> = t.g.player(P0).library[lib - 7..].to_vec();
            let spell = cast_resolve(t, P0, n, &[]);
            assert_eq!(t.library_size(P0), lib - 7);
            assert!(milled.iter().all(|c| t.zone(*c) == Zone::Graveyard(P0)));
            t.advance_to(P0, Step::PostcombatMain);
            assert_eq!(t.graveyard_size(P0), 10, "two, seven and itself");
            t.advance_to(P0, Step::End);
            let mut pick: Vec<_> = milled[..5].iter().map(|c| obj(t.g.current(*c))).collect();
            pick.extend([obj(old[0]), obj(t.g.current(spell))]);
            t.answer_choose(P0, &pick);
            t.resolve_all();
            assert_eq!(last_choice(t), (P0, 7, 7));
            assert_eq!(last_offered(t).len(), 10);
            assert_eq!(t.graveyard_size(P0), 3);
            assert!(milled[..5].iter().all(|c| exiled(t, *c)));
            assert!(exiled(t, old[0]) && exiled(t, spell));
            assert_eq!(t.zone(old[1]), Zone::Graveyard(P0));
            assert_eq!(t.zone(theirs), Zone::Graveyard(P1));
            // Cast on P1's turn, it's P1's end step; with fewer than seven cards, all of them.
            let mut t = TestGame::new(2);
            t.set_step(P1, Step::PrecombatMain);
            cast_resolve(&mut t, P0, n, &[]);
            assert_eq!(t.graveyard_size(P0), 8);
            for c in gy(&t, P0).into_iter().take(3) {
                t.g.move_object(c, Zone::Hand(P0), MoveCause::Effect, None);
            }
            t.advance_to(P1, Step::End);
            t.resolve_all();
            assert_eq!(t.graveyard_size(P0), 0);
            assert_eq!(t.g.find_in_zone(Zone::Exile, n).len(), 1);
        }),
    ]);
}

/// A card that no legal set of targets includes isn't offered as a target.
#[test]
fn a_lone_card_isnt_offered_as_one_of_two_from_a_single_graveyard() {
    cr!("601.2c", "115.1");
    // "Exile X target cards from a single graveyard." With X = 2, the only card in P1's
    // graveyard can't be one of two targets from a single graveyard: it's never a legal choice.
    let mut t = TestGame::new(2);
    let mine = [t.graveyard(P0, "Opt"), t.graveyard(P0, "Hill Giant")];
    let lone = t.graveyard(P1, "Forest");
    let c = pay(&mut t, P0, "Rats' Feast");
    mana(&mut t, P0, "CC");
    t.cast(P0, c).x(2).targets(&mine.map(obj)).go();
    assert_eq!(x_offered(&t), 2, "no graveyard has three cards");
    offers(&t, &mine.map(obj), &[obj(lone)]);
}

/// A repeatable optional cost that can't be paid even once isn't offered.
#[test]
fn a_replicate_cost_that_cant_be_paid_isnt_offered() {
    cr!("601.2b", "702.56a", "118.3");
    // "Replicate—Tap an untapped Horror you control." P0 controls no untapped Horror, so the
    // cost can't be paid even once: there is nothing to offer.
    let mut t = TestGame::new(2);
    let bolt = t.graveyard(P1, "Lightning Bolt");
    let horror = t.battlefield(P0, "Guiltfeeder");
    t.g.tap(horror);
    t.battlefield(P0, "Hill Giant");
    t.battlefield(P1, "Guiltfeeder");
    casts(&mut t, P0, "Psionic Ritual", &[obj(bolt)]);
    let offered = t
        .asked()
        .iter()
        .filter(|(_, d)| matches!(d, Decision::OptionalCost { .. }))
        .count();
    assert_eq!(offered, 0, "a cost that can't be paid isn't offered");
}

/// Cards shuffled into a library go to no position of their own in it: nobody is asked to put
/// them in an order first, as their owner is for cards put in a specific position.
#[test]
fn cards_shuffled_into_a_library_arent_put_in_an_order() {
    cr!("401.4", "701.24a");
    ruling!(
        "Plow Under",
        "The owner decides the order the two lands are stacked there."
    );
    let orders = |t: &TestGame| {
        let is = |(p, d)| matches!(d, Decision::Order { .. }).then_some(p);
        t.asked()
            .into_iter()
            .filter_map(is)
            .collect::<Vec<PlayerId>>()
    };
    // Each shuffles P0's graveyard into P0's library, and some of them the hands and P1's
    // graveyard too.
    for n in [
        "Time Spiral",
        "Paradigm Shift",
        "Temporal Cascade",
        "Finale of Revelation",
    ] {
        let mut t = TestGame::new(2);
        for p in [P0, P1] {
            for c in ["Forest", "Shock"] {
                t.hand(p, c);
                t.graveyard(p, c);
            }
        }
        let c = pay(&mut t, P0, n);
        let x = if n == "Finale of Revelation" { 10 } else { 0 };
        t.lands(P0, "Wastes", x);
        t.cast(P0, c).x(x as i64).modes(&[0]).go();
        t.resolve_all();
        assert!(shuffled(&t, P0), "{n}");
        assert!(!t.in_graveyard(P0, "Shock"), "{n}");
        assert_eq!(orders(&t), vec![], "{n}");
    }
    let mut t = TestGame::new(2);
    let lands = ["Forest", "Island"].map(|l| obj(t.battlefield(P1, l)));
    let c = pay(&mut t, P0, "Plow Under");
    t.cast(P0, c).targets(&lands).go();
    t.resolve_all();
    assert_eq!(orders(&t), [P1], "on top: their owner decides");
}
