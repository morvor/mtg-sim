//! Structure-coverage tests (item `verified-gap-4`): triggered abilities about +1/+1
//! counters that trigger whenever something enters, attacks, deals combat damage, dies, is
//! turned face up or is cast. Each case provokes its trigger, checks the counters and every
//! rider exactly, and provokes a near miss for every qualifier; every "may" is declined once
//! and every target restriction gets a decoy.

use super::vg4f_common::*;
use mtg_engine::*;

#[test]
fn counters_whenever_a_permanent_enters() {
    cr!("603.6a", "122.1a");
    cases(&[
        // "Whenever a Cave you control enters, put a +1/+1 counter on target creature you
        // control."
        ("Bat Colony", |t, n| {
            cr!("115.1d");
            let e = t.battlefield(P0, n);
            let (b, theirs, ring) = board(t);
            let g = t.battlefield(P0, "Hill Giant");
            etb(t, P0, "Wastes");
            etb(t, P1, "Captivating Cave");
            assert_eq!(aimed(t), 0, "a Cave you control");
            t.answer_targets(P0, &[obj(g)]);
            etb(t, P0, "Captivating Cave");
            offers(t, &[obj(b), obj(g)], &[obj(theirs), obj(ring), obj(e)]);
            assert_eq!(p1s(t, &[g, b]), vec![1, 0]);
        }),
        // "Whenever a Plains you control enters, put a +1/+1 counter on target creature."
        ("Koth of the Homestead", |t, n| {
            cr!("115.1d", "119.3");
            let c = t.battlefield(P0, n);
            let (b, theirs, ring) = board(t);
            // "Landfall — Whenever a land you control enters, you gain 1 life."
            etb(t, P0, "Forest");
            assert_eq!((aimed(t), t.life(P0)), (0, 21), "a land, but no Plains");
            etb(t, P1, "Plains");
            assert_eq!((aimed(t), lives(t)), (0, vec![21, 20]), "you control");
            t.answer_targets(P0, &[obj(theirs)]);
            // A nonbasic Plains.
            etb(t, P0, "Savannah");
            offers(t, &[obj(b), obj(theirs), obj(c)], &[obj(ring)]);
            assert_eq!(p1s(t, &[theirs, b, c]), vec![1, 0, 0]);
            assert_eq!(lives(t), vec![22, 20]);
        }),
        // "Whenever a creature you control enters, draw a card if its power is 3 or greater.
        // Otherwise, put two +1/+1 counters on it."
        ("Tribute to the World Tree", |t, n| {
            cr!("608.2c", "608.2h", "121.1");
            t.battlefield(P0, n);
            let g = etb(t, P0, "Hill Giant");
            assert_eq!((p1(t, g), t.hand_size(P0)), (0, 1), "power 3");
            let b = etb(t, P0, "Grizzly Bears");
            assert_eq!((p1(t, b), t.hand_size(P0)), (2, 1), "power 2");
            let theirs = etb(t, P1, "Grizzly Bears");
            let giant = etb(t, P1, "Hill Giant");
            let ring = etb(t, P0, "Sol Ring");
            assert_eq!(p1s(t, &[theirs, giant, ring]), vec![0, 0, 0]);
            assert_eq!((t.hand_size(P0), t.hand_size(P1)), (1, 0));
            // Its power as the ability resolves.
            let b2 = t.enter(P0, "Grizzly Bears");
            t.settle();
            assert_eq!(t.stack_len(), 1);
            t.g.add_counters(obj(b2), "+1/+1", 1, None);
            t.resolve_all();
            assert_eq!((p1(t, b2), t.hand_size(P0)), (1, 2));
            // It left with power 2: nothing to put counters on.
            let b3 = t.enter(P0, "Grizzly Bears");
            t.settle();
            moves(t, b3, Zone::Exile);
            assert_eq!(t.hand_size(P0), 2);
            let w = etb(t, P0, "Craw Wurm");
            assert_eq!((p1(t, w), t.hand_size(P0)), (0, 3), "power 6");
        }),
        // "Whenever a creature you control with power 5 or greater enters, you may put two
        // +1/+1 counters on it."
        ("Mighty Emergence", |t, n| {
            cr!("603.5");
            ruling!(
                "Mighty Emergence",
                "The ability checks that creature's power only once: when that creature enters."
            );
            t.battlefield(P0, n);
            let a = etb(t, P0, "Air Elemental");
            etb(t, P1, "Spined Wurm");
            // A 7/11 Vehicle.
            etb(t, P0, "Consulate Dreadnought");
            assert_eq!(asked_yes(t, P0), 0, "power 4; an opponent's; no creature");
            // Too late: it's on the battlefield already.
            plus(t, a, 2);
            assert_eq!(asked_yes(t, P0), 0);
            t.answer_yes(P0, true);
            let w = etb(t, P0, "Spined Wurm");
            assert_eq!(p1(t, w), 2);
            t.answer_yes(P0, false);
            let w = etb(t, P0, "Spined Wurm");
            assert_eq!((asked_yes(t, P0), p1(t, w)), (2, 0), "declined");
            // Its power is 2 by the time the ability resolves.
            t.answer_yes(P0, true);
            let w = t.enter(P0, "Spined Wurm");
            t.settle();
            assert_eq!(t.stack_len(), 1);
            t.g.add_counters(obj(w), "-1/-1", 3, None);
            t.resolve_all();
            assert_eq!((asked_yes(t, P0), t.pt(w)), (3, (4, 3)));
            // A static ability counts at once.
            t.battlefield(P0, "Glorious Anthem");
            t.answer_yes(P0, true);
            let a = etb(t, P0, "Air Elemental");
            assert_eq!(p1(t, a), 2);
            t.answer_yes(P0, true);
            let w = etb(t, P0, "Vorstclaw");
            assert_eq!(p1(t, w), 2, "power 8");
        }),
        // "Whenever a face-down permanent you control enters and whenever this creature or
        // another permanent you control is turned face up, put a +1/+1 counter on this
        // creature."
        ("Cryptid Inspector", |t, n| {
            cr!("708.8", "708.4");
            let c = t.battlefield(P0, n);
            etb(t, P0, "Guardian Shield-Bearer");
            assert_eq!(p1(t, c), 0, "it entered face up");
            t.lands(P0, "Wastes", 3);
            let s = t.hand(P0, "Greenbelt Radical");
            t.cast(P0, s).method(CastMethod::FaceDown(K::Disguise)).go();
            t.resolve_all();
            assert_eq!(p1(t, c), 1, "entered face down");
            // Turning it face up: one for this ability, one for Greenbelt Radical's own.
            t.lands(P0, "Forest", 7);
            let s = t.g.current(s);
            special(t, SpecialAction::TurnFaceUp { obj: s });
            assert_eq!(p1s(t, &[c, s]), vec![3, 1]);
            // An opponent's.
            jump(t, P1);
            t.lands(P1, "Wastes", 3);
            let s = t.hand(P1, "Greenbelt Radical");
            t.cast(P1, s).method(CastMethod::FaceDown(K::Disguise)).go();
            t.resolve_all();
            let s = t.g.current(s);
            assert!(t.on_battlefield(s) && t.obj_now(s).face_down);
            t.lands(P1, "Forest", 7);
            t.g.turn.priority = Some(P1);
            t.g.perform_action(P1, Action::Special(SpecialAction::TurnFaceUp { obj: s }))
                .expect("turning it face up");
            t.g.flush_events();
            t.resolve_all();
            assert_eq!((p1(t, s), p1(t, c)), (1, 3));
            // "This creature or another permanent": a second Inspector, turned face up.
            jump(t, P0);
            let c2 = t.battlefield(P0, n);
            assert!(mtg_engine::facedown::turn_face_down(&mut t.g, c2));
            t.g.recompute();
            assert_eq!(p1s(t, &[c, c2]), vec![3, 0]);
            assert!(mtg_engine::facedown::turn_face_up(&mut t.g, c2, false));
            t.settle();
            t.resolve_all();
            assert_eq!(p1s(t, &[c, c2]), vec![4, 1]);
        }),
        // "Landfall — Whenever a land you control enters, put a +1/+1 counter on target
        // creature you control."
        ("Ride the Shoopuf", |t, n| {
            cr!("115.1d");
            ruling!(
                "Ride the Shoopuf",
                "A landfall ability triggers whenever a land you control enters for any reason."
            );
            let e = t.battlefield(P0, n);
            let (b, theirs, ring) = board(t);
            let g = t.battlefield(P0, "Hill Giant");
            etb(t, P1, "Forest");
            etb(t, P0, "Sol Ring");
            assert_eq!(aimed(t), 0);
            t.answer_targets(P0, &[obj(g)]);
            etb(t, P0, "Forest");
            offers(t, &[obj(b), obj(g)], &[obj(theirs), obj(ring), obj(e)]);
            assert_eq!(p1s(t, &[g, b]), vec![1, 0]);
            // Played.
            t.answer_targets(P0, &[obj(g)]);
            let f = t.hand(P0, "Forest");
            t.play_land(P0, f).expect("a land drop");
            t.resolve_all();
            assert_eq!(p1s(t, &[g, b]), vec![2, 0]);
        }),
        // "Landfall — Whenever a land you control enters, put a +1/+1 counter on target
        // creature."
        ("Obuun, Mul Daya Ancestor", |t, n| {
            cr!("115.1d");
            let c = t.battlefield(P0, n);
            let (b, theirs, ring) = board(t);
            etb(t, P1, "Forest");
            etb(t, P0, "Sol Ring");
            assert_eq!(aimed(t), 0);
            t.answer_targets(P0, &[obj(theirs)]);
            let f = etb(t, P0, "Forest");
            offers(t, &[obj(b), obj(theirs), obj(c)], &[obj(ring), obj(f)]);
            assert_eq!(p1s(t, &[theirs, b, c]), vec![1, 0, 0]);
        }),
        // "Landfall — Whenever a land you control enters, put a +1/+1 counter on this creature.
        // It gains flying until end of turn."
        ("Fearless Fledgling", |t, n| {
            cr!("611.2a");
            let c = t.battlefield(P0, n);
            let (b, ..) = board(t);
            etb(t, P1, "Forest");
            etb(t, P0, "Sol Ring");
            assert!(p1(t, c) == 0 && !kw(t, c, K::Flying));
            etb(t, P0, "Forest");
            assert!(kw(t, c, K::Flying) && !kw(t, b, K::Flying));
            etb(t, P0, "Forest");
            assert_eq!(p1s(t, &[c, b]), vec![2, 0], "each land");
            next_turn(t);
            assert!(!kw(t, c, K::Flying));
            assert_eq!(p1(t, c), 2);
        }),
        // "Landfall — Whenever a land you control enters, you may have target player lose 3
        // life. If you do, put three +1/+1 counters on Ob Nixilis."
        ("Ob Nixilis, the Fallen", |t, n| {
            cr!("115.1d", "603.5", "608.2c", "119.3");
            let c = t.battlefield(P0, n);
            etb(t, P1, "Forest");
            etb(t, P0, "Sol Ring");
            assert_eq!(aimed(t), 0);
            t.answer_targets(P0, &[pl(P1)]);
            t.answer_yes(P0, true);
            etb(t, P0, "Forest");
            offers(t, &[pl(P0), pl(P1)], &[obj(c)]);
            assert_eq!((lives(t), p1(t, c)), (vec![20, 17], 3));
            t.answer_targets(P0, &[pl(P1)]);
            t.answer_yes(P0, false);
            etb(t, P0, "Forest");
            assert_eq!((lives(t), p1(t, c)), (vec![20, 17], 3), "declined");
            assert_eq!(asked_yes(t, P0), 2);
            t.answer_targets(P0, &[pl(P0)]);
            t.answer_yes(P0, true);
            etb(t, P0, "Forest");
            assert_eq!((lives(t), p1(t, c)), (vec![17, 17], 6));
        }),
        // "Landfall — Whenever a land you control enters, you may pay {3}{G}. If you do, put
        // two +1/+1 counters on this creature."
        ("Murasa Ranger", |t, n| {
            cr!("118.12");
            ruling!(
                "Murasa Ranger",
                "It triggers whenever you play a land, as well as whenever a spell or ability puts a land onto the battlefield under your control."
            );
            let c = t.battlefield(P0, n);
            t.lands(P0, "Forest", 4);
            etb(t, P1, "Wastes");
            etb(t, P0, "Sol Ring");
            assert_eq!(asked_yes(t, P0), 0);
            t.answer_yes(P0, false);
            etb(t, P0, "Mountain");
            assert_eq!((asked_yes(t, P0), p1(t, c)), (1, 0), "declined");
            t.answer_yes(P0, true);
            let w = t.hand(P0, "Wastes");
            t.play_land(P0, w).expect("a land drop");
            t.resolve_all();
            assert_eq!(p1(t, c), 2);
            let untapped =
                t.g.battlefield
                    .iter()
                    .filter(|o| {
                        let o = t.obj_now(**o);
                        o.controller == P0 && !o.tapped && o.chars.is(CardType::Land)
                    })
                    .count();
            assert_eq!(untapped, 2, "four of the six lands paid");
        }),
        // "Whenever an artifact you control enters, put a +1/+1 counter on target creature you
        // control."
        ("Yotian Dissident", |t, n| {
            cr!("115.1d");
            let c = t.battlefield(P0, n);
            let (b, theirs, ring) = board(t);
            etb(t, P1, "Sol Ring");
            etb(t, P0, "Glorious Anthem");
            assert_eq!(aimed(t), 0);
            t.answer_targets(P0, &[obj(b)]);
            let o = etb(t, P0, "Ornithopter");
            offers(t, &[obj(b), obj(c), obj(o)], &[obj(theirs), obj(ring)]);
            assert_eq!(p1s(t, &[b, c, o]), vec![1, 0, 0]);
        }),
        // "Whenever an artifact you control enters, put a +1/+1 counter on target creature."
        ("Mm'menon, Uthros Exile", |t, n| {
            cr!("115.1d");
            let c = t.battlefield(P0, n);
            let (b, theirs, ring) = board(t);
            etb(t, P1, "Sol Ring");
            etb(t, P0, "Glorious Anthem");
            assert_eq!(aimed(t), 0);
            t.answer_targets(P0, &[obj(theirs)]);
            etb(t, P0, "Sol Ring");
            offers(t, &[obj(b), obj(c), obj(theirs)], &[obj(ring)]);
            assert_eq!(p1s(t, &[theirs, b, c]), vec![1, 0, 0]);
        }),
    ]);
}

#[test]
fn counters_whenever_a_creature_attacks() {
    cr!("508.3a", "122.1a");
    cases(&[
        // "Whenever a commander you control attacks, put a +1/+1 counter on it."
        ("Keleth, Sunmane Familiar", |t, n| {
            cr!("903.3d");
            let c = t.battlefield(P0, n);
            let (b, theirs, _) = board(t);
            let b2 = t.battlefield(P0, "Hill Giant");
            // P1's commander, controlled by P0.
            let stolen = t.battlefield(P1, "Isamaru, Hound of Konda");
            give(t, stolen, P0);
            for x in [b, stolen, theirs] {
                crown(t, x);
            }
            swing(t, P1, &[c, b, b2, stolen]);
            assert_eq!(p1s(t, &[b, stolen]), vec![1, 1], "a commander you control");
            assert_eq!(p1s(t, &[c, b2]), vec![0, 0]);
            at(t, P1, Step::PrecombatMain);
            swing(t, P0, &[theirs]);
            assert_eq!(p1s(t, &[theirs, b]), vec![0, 1], "an opponent's");
        }),
        // "Whenever a creature you control attacks alone, put a +1/+1 counter on it."
        ("Black Panther, Claws of Bast", |t, n| {
            cr!("506.5");
            let c = t.battlefield(P0, n);
            let (b, theirs, _) = board(t);
            swing(t, P1, &[b]);
            assert_eq!(p1s(t, &[b, c]), vec![1, 0]);
            assert_eq!(t.life(P1), 17);
            at(t, P1, Step::PrecombatMain);
            swing(t, P0, &[theirs]);
            assert_eq!(p1s(t, &[theirs, b, c]), vec![0, 1, 0], "an opponent's");
            swing_next_turn(t, P1, &[b, c]);
            assert_eq!(p1s(t, &[b, c]), vec![1, 0], "not alone");
            next_turn(t);
            swing_next_turn(t, P1, &[c]);
            assert_eq!(p1s(t, &[b, c]), vec![1, 1], "itself");
        }),
        // "Whenever a creature you control attacks alone, put a +1/+1 counter on it. Then
        // surveil X, where X is the number of counters on it."
        ("Spider-Man Noir", |t, n| {
            cr!("506.5", "701.25a", "608.2h");
            let c = t.battlefield(P0, n);
            let (b, theirs, _) = board(t);
            t.g.add_counters(obj(b), "charge", 2, None);
            plus(t, c, 7);
            swing(t, P1, &[b]);
            assert_eq!(p1s(t, &[b, c]), vec![1, 7]);
            assert_eq!(surveils(t), vec![3], "every counter on it");
            assert!(only_p0_looks(t));
            at(t, P1, Step::PrecombatMain);
            swing(t, P0, &[theirs]);
            assert_eq!(p1(t, theirs), 0, "an opponent's");
            swing_next_turn(t, P1, &[b, c]);
            assert_eq!(p1s(t, &[b, c]), vec![1, 7], "not alone");
            assert_eq!(surveils(t), vec![3]);
        }),
        // "Whenever a creature you control with a +1/+1 counter on it attacks, each opponent
        // loses 1 life and you gain 1 life."
        ("Tenured Inkcaster", |t, n| {
            cr!("119.3");
            *t = TestGame::new(3);
            // "When this creature enters, put a +1/+1 counter on target creature."
            let b = t.battlefield(P0, "Grizzly Bears");
            t.answer_targets(P0, &[obj(b)]);
            etb(t, P0, n);
            let b2 = with_p1p1(t, P0, "Grizzly Bears", 2);
            let plain = t.battlefield(P0, "Memnite");
            t.g.add_counters(obj(plain), "charge", 1, None);
            let theirs = with_p1p1(t, P1, "Memnite", 1);
            // 3 + 4 + 1 combat damage to P1; two abilities.
            t.advance_to(P0, Step::PrecombatMain);
            swing(t, P1, &[b, b2, plain]);
            assert_eq!(lives(t), vec![22, 10, 18]);
            at(t, P1, Step::PrecombatMain);
            swing(t, P2, &[theirs]);
            assert_eq!(lives(t), vec![22, 10, 16], "an opponent's");
        }),
        // "Whenever a creature you control with a +1/+1 counter on it attacks, you may have
        // that creature deal 1 damage to target player or planeswalker."
        ("Rage Forger", |t, n| {
            cr!("603.5", "115.1d", "120.3a", "120.3c");
            let c = t.battlefield(P0, n);
            let (b, theirs, _) = board(t);
            plus(t, b, 1);
            plus(t, theirs, 1);
            let jace = t.battlefield(P1, "Jace Beleren");
            t.answer_targets(P0, &[obj(jace)]);
            t.answer_yes(P0, true);
            swing(t, P1, &[b, c]);
            offers(t, &[pl(P0), pl(P1), obj(jace)], &[obj(theirs), obj(b)]);
            assert_eq!(aimed(t), 1, "the one with a counter");
            assert_eq!(dealt(t, b, obj(jace)), 1, "that creature deals it");
            assert_eq!(t.counters(jace, "loyalty"), 2);
            assert_eq!(lives(t), vec![20, 15]);
            at(t, P1, Step::PrecombatMain);
            swing(t, P0, &[theirs]);
            assert_eq!((aimed(t), lives(t)), (1, vec![17, 15]), "an opponent's");
            t.answer_targets(P0, &[pl(P1)]);
            t.answer_yes(P0, false);
            swing_next_turn(t, P1, &[b]);
            assert_eq!((aimed(t), asked_yes(t, P0)), (2, 2));
            assert_eq!(lives(t), vec![17, 12], "declined");
        }),
    ]);
}

#[test]
fn counters_whenever_combat_damage_is_dealt() {
    cr!("510.2", "122.1a");
    cases(&[
        // "Whenever a Gamma or Villain you control deals combat damage to a player, put that
        // many +1/+1 counters on Abomination."
        ("Abomination, Irradiated Brute", |t, n| {
            *t = TestGame::new(3);
            let c = t.battlefield(P0, n);
            let (b, theirs, _) = board(t);
            // A Gamma Scientist, a Human Hero Villain, and P1's Gamma Villain.
            let hulk = t.battlefield(P0, "Professor Hulk");
            let widow = t.battlefield(P0, "White Widow, Free Agent");
            let their_gamma = t.battlefield(P1, "Gamma Grotesque");
            swing(t, P1, &[hulk]);
            assert_eq!(p1(t, c), 6, "a Gamma");
            set_life(t, P1, 40);
            swing_next_turn(t, P1, &[widow, b]);
            assert_eq!(p1(t, c), 8, "a Villain; not the Bears");
            hits(t, widow, pl(P1), 1);
            assert_eq!(p1(t, c), 8, "noncombat damage");
            at(t, P1, Step::PrecombatMain);
            swing(t, P0, &[their_gamma]);
            assert_eq!(p1(t, c), 8, "an opponent's");
            // Damage to a creature: White Widow blocked by a Wall.
            let wall = t.battlefield(P1, "Wall of Stone");
            next_main(t, P0);
            combat(t, &[(widow, pl(P1))], &[(wall, widow)]);
            assert_eq!(p1(t, c), 8, "to a player");
            assert_eq!(p1s(t, &[b, hulk, widow, theirs]), vec![0, 0, 0, 0]);
            swing_next_turn(t, P2, &[c]);
            assert_eq!(p1(t, c), 20, "its own 12 damage, to another player");
            assert_eq!(t.life(P2), 20 - 12);
        }),
        // "Whenever a creature you control deals combat damage during your turn, put that many
        // +1/+1 counters on it."
        ("Quilled Greatwurm", |t, n| {
            let c = t.battlefield(P0, n);
            let (b, theirs, _) = board(t);
            let ox = t.battlefield(P0, "Pillarfield Ox");
            let giant = t.battlefield(P1, "Hill Giant");
            let three = t.battlefield(P0, "Hill Giant");
            // To a player, and to a creature, which deals damage too and isn't P0's.
            let all = [(b, pl(P1)), (ox, pl(P1)), (three, pl(P1))];
            combat(t, &all, &[(giant, ox)]);
            assert_eq!(p1s(t, &[b, ox, three, c]), vec![2, 2, 3, 0]);
            assert_eq!((damage(t, ox), damage(t, giant)), (3, 2));
            assert_eq!(p1(t, giant), 0, "a creature you control");
            hits(t, b, pl(P1), 3);
            assert_eq!(p1(t, b), 2, "noncombat damage");
            at(t, P1, Step::PrecombatMain);
            let ox2 = t.battlefield(P0, "Pillarfield Ox");
            combat(t, &[(theirs, pl(P0))], &[(ox2, theirs)]);
            assert_eq!(p1s(t, &[ox2, theirs]), vec![0, 0], "not your turn");
            // One that doesn't survive gets none.
            let mem = t.battlefield(P0, "Memnite");
            let rats = t.battlefield(P1, "Typhoid Rats");
            next_main(t, P0);
            combat(t, &[(mem, pl(P1))], &[(rats, mem)]);
            assert!(!t.on_battlefield(mem) && t.stack_len() == 0);
        }),
        // "Whenever a creature you control with a +1/+1 counter on it deals combat damage to a
        // player, that player discards a card."
        ("Oona's Blackguard", |t, n| {
            cr!("701.9a", "701.9b");
            *t = TestGame::new(3);
            t.battlefield(P0, n);
            let (b, theirs, _) = board(t);
            // "Each other Rogue creature you control enters with an additional +1/+1 counter on
            // it."
            let rogue = etb(t, P0, "Krovikan Scoundrel");
            assert_eq!(p1(t, rogue), 1);
            plus(t, theirs, 1);
            let keep = t.hand(P1, "Forest");
            let lose = t.hand(P1, "Wastes");
            t.hand(P0, "Forest");
            t.answer_choose(P1, &[obj(lose)]);
            next_main(t, P0);
            let h1 = t.hand_size(P1);
            swing(t, P1, &[b]);
            assert_eq!(t.hand_size(P1), h1, "without a counter");
            next_main(t, P0);
            let (h0, h1) = (t.hand_size(P0), t.hand_size(P1));
            swing(t, P1, &[rogue]);
            assert_eq!(t.hand_size(P1), h1 - 1);
            assert_eq!(t.zone(lose), Zone::Graveyard(P1), "that player chooses");
            assert_eq!(t.zone(keep), Zone::Hand(P1));
            hits(t, rogue, pl(P1), 1);
            assert_eq!(t.hand_size(P1), h1 - 1, "noncombat damage");
            at(t, P1, Step::PrecombatMain);
            swing(t, P0, &[theirs]);
            assert_eq!(t.hand_size(P0), h0, "an opponent's");
            let wall = t.battlefield(P1, "Wall of Stone");
            next_main(t, P0);
            let h1 = t.hand_size(P1);
            combat(t, &[(rogue, pl(P1))], &[(wall, rogue)]);
            assert_eq!(
                (damage(t, wall) > 0, t.hand_size(P1)),
                (true, h1),
                "a player"
            );
            next_main(t, P0);
            let h = [P0, P1, P2].map(|p| t.hand_size(p));
            swing(t, P2, &[rogue]);
            let now = [P0, P1, P2].map(|p| t.hand_size(p));
            assert_eq!(now, [h[0], h[1], h[2] - 1], "that player");
        }),
        // "Whenever a creature you control with deathtouch deals combat damage to a player, put
        // a +1/+1 counter on it."
        ("White Widow, Yelena Belova", |t, n| {
            cr!("702.2b");
            *t = TestGame::new(3);
            let c = t.battlefield(P0, n);
            let (b, _, _) = board(t);
            let rats = t.battlefield(P0, "Typhoid Rats");
            let theirs = t.battlefield(P1, "Typhoid Rats");
            swing(t, P1, &[c, b, rats]);
            assert_eq!(p1s(t, &[c, rats, b]), vec![1, 1, 0]);
            hits(t, rats, pl(P1), 1);
            assert_eq!(p1(t, rats), 1, "noncombat damage");
            at(t, P1, Step::PrecombatMain);
            swing(t, P0, &[theirs]);
            assert_eq!(p1s(t, &[theirs, c, rats]), vec![0, 1, 1], "an opponent's");
            let wall = t.battlefield(P1, "Wall of Stone");
            next_main(t, P0);
            combat(t, &[(rats, pl(P1))], &[(wall, rats)]);
            assert!(!t.on_battlefield(wall));
            assert_eq!(p1(t, rats), 1, "to a creature");
            swing_next_turn(t, P2, &[rats]);
            assert_eq!(p1(t, rats), 2, "to another player");
        }),
        // "Whenever a renowned creature you control deals combat damage to a player, double the
        // number of +1/+1 counters on it."
        ("Aragorn, Hornburg Hero", |t, n| {
            cr!("701.10e", "702.112a", "702.112b");
            ruling!(
                "Aragorn, Hornburg Hero",
                "Since it wasn't renowned when it dealt combat damage, Aragorn, Hornburg Hero's last ability won't trigger"
            );
            *t = TestGame::new(3);
            let c = t.battlefield(P0, n);
            let (b, _, _) = board(t);
            let theirs = t.battlefield(P1, "Topan Freeblade");
            plus(t, theirs, 1);
            plus(t, b, 2);
            swing(t, P1, &[b]);
            assert!(t.obj_now(b).renowned);
            assert_eq!(p1s(t, &[b, c]), vec![3, 0], "renown 1 only");
            hits(t, b, pl(P1), 1);
            assert_eq!(p1(t, b), 3, "noncombat damage");
            set_life(t, P1, 100);
            // Renowned now: doubled, and renown 1 does nothing more. Hill Giant isn't.
            t.g.add_counters(obj(b), "charge", 1, None);
            let g = t.battlefield(P0, "Hill Giant");
            plus(t, g, 2);
            swing_next_turn(t, P1, &[b, g]);
            assert_eq!(p1s(t, &[b, g, c]), vec![6, 3, 0]);
            assert_eq!(t.counters(b, "charge"), 1, "+1/+1 counters only");
            // P1's own: renown 1 of Topan Freeblade, then nothing doubles.
            at(t, P1, Step::PrecombatMain);
            swing(t, P0, &[theirs]);
            assert!(t.obj_now(theirs).renowned);
            assert_eq!(p1(t, theirs), 2);
            next_turn(t);
            at(t, P1, Step::PrecombatMain);
            swing(t, P0, &[theirs]);
            assert_eq!(p1(t, theirs), 2, "a creature you control");
            let wall = t.battlefield(P1, "Wall of Stone");
            next_main(t, P0);
            combat(t, &[(b, pl(P1))], &[(wall, b)]);
            assert_eq!(p1(t, b), 6, "to a player");
            swing_next_turn(t, P2, &[b]);
            assert_eq!(p1(t, b), 12, "to another player");
        }),
    ]);
}

#[test]
fn counters_whenever_a_creature_dies() {
    cr!("700.4", "603.6c", "603.10a", "122.1a");
    cases(&[
        // "Whenever a creature dealt damage by enchanted creature this turn dies, put a +1/+1
        // counter on that creature."
        ("Vampiric Embrace", |t, n| {
            interp!("vampiric-embrace-counter-on-the-enchanted-creature");
            let (b, theirs, _) = board(t);
            let wurm = t.battlefield(P1, "Vorstclaw");
            let spared = t.battlefield(P1, "Hill Giant");
            let a = t.battlefield(P0, n);
            attach(t, a, b);
            let other = t.battlefield(P0, "Hill Giant");
            assert_eq!(t.pt(b), (4, 4));
            hits(t, b, obj(wurm), 1);
            hits(t, other, obj(spared), 1);
            kill(t, spared);
            kill(t, theirs);
            let jace = t.battlefield(P1, "Jace Beleren");
            hits(t, b, obj(jace), 3);
            assert!(!t.on_battlefield(jace), "a planeswalker");
            assert_eq!(p1(t, b), 0, "no creature dealt damage by it");
            kill(t, wurm);
            assert_eq!(p1s(t, &[b, other]), vec![1, 0], "the enchanted creature");
            // Dealt damage in an earlier turn; exiled.
            let w2 = t.battlefield(P1, "Vorstclaw");
            hits(t, b, obj(w2), 1);
            next_turn(t);
            kill(t, w2);
            let w3 = t.battlefield(P1, "Vorstclaw");
            hits(t, b, obj(w3), 1);
            moves(t, w3, Zone::Exile);
            assert_eq!(p1(t, b), 1);
            // One of P0's own, dealt lethal damage.
            hits(t, b, obj(other), 3);
            assert_eq!(p1(t, b), 2);
        }),
        // "Whenever a creature token dies, put a +1/+1 counter on Joel and draw a card. This
        // ability triggers only once each turn."
        ("Joel, Resolute Survivor", |t, n| {
            cr!("121.1");
            let c = t.battlefield(P0, n);
            let (b, _, _) = board(t);
            let mine = makes_tokens(t, P0, "Raise the Alarm");
            let theirs = makes_tokens(t, P1, "Raise the Alarm");
            kill(t, b);
            moves(t, mine[0], Zone::Exile);
            assert_eq!((p1(t, c), t.hand_size(P0)), (0, 0), "a token that dies");
            kill(t, theirs[0]);
            assert_eq!((p1(t, c), t.hand_size(P0)), (1, 1), "any player's");
            assert_eq!(t.hand_size(P1), 0, "you draw");
            kill(t, mine[1]);
            assert_eq!((p1(t, c), t.hand_size(P0)), (1, 1), "once each turn");
            next_turn(t);
            kill(t, theirs[1]);
            assert_eq!((p1(t, c), t.hand_size(P0)), (2, 2), "the next turn");
            // A noncreature token.
            next_main(t, P0);
            let h = t.hand_size(P0);
            // "When this creature enters, investigate."
            etb(t, P0, "Thraben Inspector");
            let clue = *all_tokens(t, P0).last().expect("a Clue");
            assert!(t.obj_now(clue).chars.has_subtype("Clue"));
            kill(t, clue);
            assert_eq!((p1(t, c), t.hand_size(P0)), (2, h));
        }),
        // "Whenever a creature you control dies, put a +1/+1 counter on equipped creature."
        ("Ghost Lantern // Bind Spirit", |t, n| {
            let (b, theirs, ring) = board(t);
            let e = t.battlefield(P0, n);
            let x = t.battlefield(P0, "Hill Giant");
            let y = t.battlefield(P0, "Hill Giant");
            attach(t, e, b);
            kill(t, theirs);
            kill(t, ring);
            moves(t, y, Zone::Exile);
            assert_eq!(p1(t, b), 0);
            kill(t, x);
            assert_eq!(p1(t, b), 1);
            // The equipped creature itself dies: nothing to put a counter on.
            let z = t.battlefield(P0, "Hill Giant");
            kill(t, b);
            assert_eq!(p1(t, z), 0);
            attach(t, e, z);
            let w = t.battlefield(P0, "Hill Giant");
            kill(t, w);
            assert_eq!(p1(t, z), 1);
        }),
        // "Whenever a creature you control with a +1/+1 counter on it dies, put a +1/+1 counter
        // on this artifact."
        ("Explorer's Cache", |t, n| {
            // "This artifact enters with two +1/+1 counters on it."
            let c = etb(t, P0, n);
            assert_eq!(p1(t, c), 2);
            let (b, theirs, ring) = board(t);
            plus(t, theirs, 1);
            plus(t, ring, 1);
            t.g.add_counters(obj(b), "charge", 1, None);
            for x in [b, theirs, ring] {
                kill(t, x);
            }
            let b = with_p1p1(t, P0, "Grizzly Bears", 1);
            moves(t, b, Zone::Exile);
            assert_eq!(p1(t, c), 2);
            let b = with_p1p1(t, P0, "Grizzly Bears", 3);
            kill(t, b);
            assert_eq!(p1(t, c), 3, "one, however many it had");
        }),
        // "Whenever a nontoken creature an opponent controls dies, put a +1/+1 counter on each
        // creature you control."
        ("Fire Nation Sentinels", |t, n| {
            *t = TestGame::new(3);
            let c = t.battlefield(P0, n);
            let (b, theirs, ring) = board(t);
            let spare = t.battlefield(P0, "Hill Giant");
            let their_ring = t.battlefield(P1, "Sol Ring");
            let their2 = t.battlefield(P1, "Hill Giant");
            let their3 = t.battlefield(P1, "Hill Giant");
            let tokens = makes_tokens(t, P1, "Raise the Alarm");
            for x in [tokens[0], spare, their_ring] {
                kill(t, x);
            }
            moves(t, their3, Zone::Exile);
            assert_eq!(p1s(t, &[c, b]), vec![0, 0]);
            kill(t, theirs);
            assert_eq!(p1s(t, &[c, b]), vec![1, 1]);
            assert_eq!(p1s(t, &[their2, tokens[1], ring]), vec![0, 0, 0]);
            let p2s = t.battlefield(P2, "Grizzly Bears");
            kill(t, p2s);
            assert_eq!(p1s(t, &[c, b]), vec![2, 2], "another opponent's");
        }),
    ]);
}

#[test]
fn counters_whenever_a_spell_is_cast_or_a_counter_is_removed() {
    cr!("122.1a");
    cases(&[
        // "Whenever a player casts a Giant spell, you may put a +1/+1 counter on this
        // creature."
        ("Elvish Handservant", |t, n| {
            cr!("603.5", "702.73a", "601.2i");
            let c = t.battlefield(P0, n);
            let (b, theirs, _) = board(t);
            t.answer_yes(P0, true);
            cast_resolve(t, P0, "Hill Giant", &[]);
            assert_eq!(p1(t, c), 1);
            t.answer_yes(P0, false);
            cast_resolve(t, P0, "Hill Giant", &[]);
            assert_eq!((asked_yes(t, P0), p1(t, c)), (2, 1), "declined");
            cast_resolve(t, P0, "Grizzly Bears", &[]);
            bolt(t, P1, pl(P0));
            etb(t, P0, "Hill Giant");
            assert_eq!(asked_yes(t, P0), 2, "a Giant spell that is cast");
            // P1's kindred instant with changeling.
            t.answer_yes(P0, true);
            cast_resolve(t, P1, "Crib Swap", &[obj(b)]);
            assert_eq!((asked_yes(t, P0), p1s(t, &[c, theirs])), (3, vec![2, 0]));
        }),
        // "Whenever a player casts a black spell, you may pay {B}. If you do, put a +1/+1
        // counter on Purraj."
        ("Purraj of Urborg", |t, n| {
            cr!("118.12", "601.2i");
            let c = t.battlefield(P0, n);
            bolt(t, P0, pl(P1));
            let s = t.battlefield(P0, "Swamp");
            t.answer_yes(P0, false);
            cast_resolve(t, P1, "Dark Ritual", &[]);
            assert_eq!((asked_yes(t, P0), p1(t, c)), (1, 0), "declined");
            assert!(!tapped(t, s));
            t.answer_yes(P0, true);
            cast_resolve(t, P1, "Dark Ritual", &[]);
            assert_eq!((p1(t, c), tapped(t, s)), (1, true));
            // P0's own, paid with a Swamp each.
            let s = t.battlefield(P0, "Swamp");
            let d = t.hand(P0, "Typhoid Rats");
            t.battlefield(P0, "Swamp");
            t.answer_yes(P0, true);
            t.cast(P0, d).go();
            t.resolve_all();
            assert_eq!((p1(t, c), tapped(t, s)), (2, true));
            let asked = asked_yes(t, P0);
            t.battlefield(P0, "Swamp");
            etb(t, P0, "Typhoid Rats");
            bolt(t, P1, pl(P0));
            assert_eq!(
                (asked_yes(t, P0), p1(t, c)),
                (asked, 2),
                "a black spell cast"
            );
        }),
        // "Whenever a player casts a spell, if it isn't that player's turn, choose one — • Put
        // a +1/+1 counter on Vision. • Vision phases out."
        ("Vision, Synthezoid Avenger", |t, n| {
            cr!("603.4", "700.2b", "702.26b", "702.26c", "601.2i");
            let c = t.battlefield(P0, n);
            bolt(t, P0, pl(P1));
            assert_eq!(modes_asked(t), 0, "that player's turn");
            modes(t, &[0]);
            bolt(t, P1, pl(P0));
            assert_eq!(last_modes(t), (vec![0, 1], 1, 1));
            assert_eq!((p1(t, c), t.obj_now(c).phased_out), (1, false));
            at(t, P1, Step::PrecombatMain);
            bolt(t, P1, pl(P0));
            assert_eq!((modes_asked(t), p1(t, c)), (1, 1), "that player's turn");
            modes(t, &[1]);
            bolt(t, P0, pl(P1));
            assert_eq!((modes_asked(t), p1(t, c)), (2, 1));
            assert!(t.obj_now(c).phased_out);
            modes(t, &[0]);
            bolt(t, P0, pl(P1));
            assert_eq!((modes_asked(t), p1(t, c)), (2, 1), "it doesn't exist");
            t.clear_answers();
            t.advance_to(P0, Step::Upkeep);
            assert!(!t.obj_now(c).phased_out, "until your next turn");
            assert_eq!(p1(t, c), 1);
        }),
        // "Whenever a time counter is removed from this card while it's exiled, you may put a
        // +1/+1 counter on target creature."
        ("Fungal Behemoth", |t, n| {
            cr!("702.62a", "603.5", "115.1d");
            let (b, theirs, ring) = board(t);
            let card = t.hand(P0, n);
            t.lands(P0, "Forest", 4);
            t.answer(P0, DecisionKind::X, Answer::Number(2));
            special(t, SpecialAction::Suspend { card });
            let s = t.g.current(card);
            assert_eq!((t.zone(s), t.counters(s, "time")), (Zone::Exile, 2));
            // Removed from one on the battlefield: nothing.
            plus(t, b, 1);
            let other = t.battlefield(P0, n);
            t.g.add_counters(obj(other), "time", 1, None);
            t.g.remove_counters(obj(other), "time", 1);
            t.resolve_all();
            assert_eq!(aimed(t), 0, "while it's exiled");
            moves(t, other, Zone::Exile);
            quiet(t, P1, Step::Upkeep);
            t.answer_targets(P0, &[obj(theirs)]);
            t.answer_yes(P0, true);
            at(t, P0, Step::Upkeep);
            assert_eq!(t.counters(s, "time"), 1);
            offers(t, &[obj(b), obj(theirs)], &[obj(ring)]);
            assert_eq!(p1s(t, &[b, theirs]), vec![1, 1]);
            // Declined.
            let n0 = asked_yes(t, P0);
            next_turn(t);
            t.g.add_counters(obj(s), "time", 1, None);
            t.answer_targets(P0, &[obj(b)]);
            t.answer_yes(P0, false);
            at(t, P0, Step::Upkeep);
            assert_eq!((t.counters(s, "time"), asked_yes(t, P0)), (1, n0 + 1));
            assert_eq!(p1s(t, &[b, theirs]), vec![1, 1]);
        }),
    ]);
}
