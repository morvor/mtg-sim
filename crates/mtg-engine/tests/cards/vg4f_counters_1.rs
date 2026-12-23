//! Structure-coverage tests (item `verified-gap-4`): triggered abilities about +1/+1
//! counters that trigger at the beginning of combat, a second main phase or an end step.
//! Each case provokes its trigger, checks the counters and every rider exactly, and provokes
//! a near miss for every qualifier; every "may" is declined once and every target
//! restriction gets a decoy.

use super::vg4f_common::*;
use mtg_engine::*;

#[test]
fn combat_counters_with_a_condition() {
    cr!("603.2b", "603.4", "122.1a", "608.2a");
    cases(&[
        // "At the beginning of combat on your turn, another target creature you control gets
        // +1/+1 until end of turn. If you've scried or surveilled this turn, put a +1/+1
        // counter on that creature instead."
        ("Desperate Futurescribe", |t, n| {
            let c = t.battlefield(P0, n);
            let (b, theirs, ring) = board(t);
            let g = t.battlefield(P0, "Hill Giant");
            t.answer_targets(P0, &[obj(b)]);
            at(t, P0, COMBAT);
            offers(t, &[obj(b), obj(g)], &[obj(c), obj(theirs), obj(ring)]);
            assert_eq!((t.pt(b), p1(t, b)), ((3, 3), 0));
            quiet(t, P1, COMBAT);
            assert_eq!(t.pt(b), (2, 2), "until end of turn");
            // P0 scries on P1's turn, and P1 does both on P0's: P0 hasn't this turn.
            cast_resolve(t, P0, "Opt", &[]);
            at(t, P0, Step::PrecombatMain);
            cast_resolve(t, P1, "Opt", &[]);
            cast_resolve(t, P1, "Consider", &[]);
            t.answer_targets(P0, &[obj(b)]);
            at(t, P0, COMBAT);
            assert_eq!((t.pt(b), p1(t, b)), ((3, 3), 0));
            next_main(t, P0);
            cast_resolve(t, P0, "Opt", &[]);
            assert_eq!(scries(t), vec![1, 1]);
            t.answer_targets(P0, &[obj(b)]);
            at(t, P0, COMBAT);
            assert_eq!((t.pt(b), p1(t, b)), ((3, 3), 1), "instead");
            next_main(t, P0);
            cast_resolve(t, P0, "Consider", &[]);
            cast_resolve(t, P0, "Consider", &[]);
            assert_eq!(surveils(t), vec![1, 1]);
            t.answer_targets(P0, &[obj(b)]);
            at(t, P0, COMBAT);
            assert_eq!((t.pt(b), p1(t, b)), ((4, 4), 2), "surveilled, twice");
            at(t, P1, Step::Upkeep);
            assert_eq!(t.pt(b), (4, 4), "the counters stay");
        }),
        // "At the beginning of combat on your turn, if you control a Basri planeswalker, put
        // a +1/+1 counter on this creature."
        ("Adherent of Hope", |t, n| {
            let c = t.battlefield(P0, n);
            t.battlefield(P0, "Jace Beleren");
            t.battlefield(P1, "Basri Ket");
            quiet(t, P0, COMBAT);
            let basri = t.battlefield(P0, "Basri Ket");
            quiet(t, P1, COMBAT);
            trigger_at(t, P0, COMBAT, 1);
            t.resolve_all();
            assert_eq!((p1(t, c), t.pt(c)), (1, (3, 2)));
            next_main(t, P0);
            trigger_at(t, P0, COMBAT, 1);
            moves(t, basri, Zone::Exile);
            assert_eq!(p1(t, c), 1, "no Basri as it resolves");
        }),
        // "Lieutenant — At the beginning of combat on your turn, if you control your
        // commander, put a +1/+1 counter on each creature you control."
        ("Loyal Guardian", |t, n| {
            ruling!(
                "Loyal Guardian",
                "you need to control only one for the lieutenant effect to happen"
            );
            cr!("903.3d");
            let c = t.battlefield(P0, n);
            let (b, theirs, ring) = board(t);
            let kept = t.battlefield(P0, "Isamaru, Hound of Konda");
            // P0 controls P1's commander, and P1 controls P0's.
            let other = t.battlefield(P1, "Kytheon, Hero of Akros // Gideon, Battle-Forged");
            crown(t, other);
            give(t, other, P0);
            crown(t, kept);
            give(t, kept, P1);
            quiet(t, P0, COMBAT);
            give(t, kept, P0);
            quiet(t, P1, COMBAT);
            trigger_at(t, P0, COMBAT, 1);
            t.resolve_all();
            assert_eq!(p1s(t, &[c, b, kept, other]), vec![1; 4]);
            assert_eq!(p1s(t, &[theirs, ring]), vec![0, 0]);
            // Two commanders of P0's: still one ability.
            ruling!(
                "Loyal Guardian",
                "The lieutenant effect happens only once each combat"
            );
            crown(t, b);
            next_main(t, P0);
            trigger_at(t, P0, COMBAT, 1);
            t.resolve_all();
            assert_eq!(p1(t, c), 2);
            // Two commanders of P0's, one of them under P1's control.
            give(t, b, P1);
            next_main(t, P0);
            trigger_at(t, P0, COMBAT, 1);
            t.resolve_all();
            assert_eq!(p1s(t, &[c, b]), vec![3, 2]);
            give(t, b, P0);
            ruling!(
                "Loyal Guardian",
                "If you don't control your commander as the lieutenant ability resolves"
            );
            next_main(t, P0);
            trigger_at(t, P0, COMBAT, 1);
            give(t, kept, P1);
            moves(t, b, Zone::Exile);
            assert_eq!((t.stack_len(), p1(t, c)), (0, 3));
        }),
        // "At the beginning of combat on your turn, if you've cast a noncreature spell this
        // turn, put a +1/+1 counter on Lockjaw. When you do, Lockjaw and up to one other
        // target creature you control can't be blocked this turn."
        ("Lockjaw, Slobbering Teleporter", |t, n| {
            cr!("603.12", "509.1b", "115.6");
            let c = t.battlefield(P0, n);
            let (b, w, ring) = board(t);
            let b2 = t.battlefield(P0, "Grizzly Bears");
            cast_resolve(t, P0, "Grizzly Bears", &[]);
            cast_resolve(t, P1, "Opt", &[]);
            quiet(t, P0, COMBAT);
            at(t, P1, Step::PrecombatMain);
            cast_resolve(t, P0, "Opt", &[]);
            quiet(t, P1, COMBAT);
            quiet(t, P0, COMBAT);
            next_main(t, P0);
            cast_resolve(t, P0, "Opt", &[]);
            let k = aimed(t);
            trigger_at(t, P0, COMBAT, 1);
            assert_eq!(aimed(t), k, "the target is chosen when the counter was put");
            t.answer_targets(P0, &[obj(b)]);
            t.resolve();
            assert_eq!((p1(t, c), t.stack_len()), (1, 1), "a reflexive trigger");
            offers_n(t, (0, 1), &[obj(b), obj(b2)], &[obj(c), obj(w), obj(ring)]);
            t.resolve();
            swing(t, P1, &[c, b, b2]);
            assert!(!could_block(t, w, c) && !could_block(t, w, b));
            assert!(could_block(t, w, b2), "not chosen");
            assert_eq!((p1(t, b), p1(t, c)), (0, 1));
            // This turn only.
            swing_next_turn(t, P1, &[c, b]);
            assert!(could_block(t, w, c) && could_block(t, w, b));
            // "Up to one": none.
            next_main(t, P0);
            cast_resolve(t, P0, "Opt", &[]);
            t.answer_targets(P0, &[]);
            swing(t, P1, &[c, b]);
            assert_eq!(p1(t, c), 2);
            assert!(!could_block(t, w, c) && could_block(t, w, b));
            // "When you do": Solemnity ("Counters can't be put on ... creatures ...").
            t.battlefield(P0, "Solemnity");
            next_main(t, P0);
            cast_resolve(t, P0, "Opt", &[]);
            let k = aimed(t);
            swing(t, P1, &[c]);
            assert_eq!((p1(t, c), aimed(t)), (2, k), "no reflexive trigger");
            assert!(could_block(t, w, c));
        }),
        // "Coven — At the beginning of combat on your turn, put a +1/+1 counter on up to one
        // target creature you control. Then if you control three or more creatures with
        // different powers, draw a card."
        ("Leinore, Autumn Sovereign", |t, n| {
            cr!("608.2c", "115.6");
            // Leinore is 0/4.
            let c = t.battlefield(P0, n);
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Air Elemental");
            let ring = t.battlefield(P0, "Sol Ring");
            t.answer_targets(P0, &[obj(a)]);
            at(t, P0, COMBAT);
            offers_n(
                t,
                (0, 1),
                &[obj(a), obj(b), obj(c)],
                &[obj(theirs), obj(ring)],
            );
            assert_eq!(p1s(t, &[a, b, c]), vec![1, 0, 0]);
            assert_eq!(t.hand_size(P0), 1, "0, 2 and 3, once the counter is put");
            assert_eq!(t.hand_size(P1), 0);
            quiet(t, P1, COMBAT);
            ruling!(
                "Leinore, Autumn Sovereign",
                "aren't three creatures with different powers"
            );
            // 0, 3 and 3 (the opponent's 4 doesn't count).
            at(t, P0, Step::PrecombatMain);
            let h = t.hand_size(P0);
            t.answer_targets(P0, &[obj(b)]);
            at(t, P0, COMBAT);
            assert_eq!((p1(t, b), t.hand_size(P0)), (1, h));
            // No target: the ability still resolves, with 0, 3, 3, 1 and 6.
            t.battlefield(P0, "Memnite");
            t.battlefield(P0, "Craw Wurm");
            next_main(t, P0);
            let h = t.hand_size(P0);
            t.answer_targets(P0, &[]);
            at(t, P0, COMBAT);
            assert_eq!(p1s(t, &[a, b, c]), vec![1, 1, 0]);
            assert_eq!(t.hand_size(P0), h + 1);
        }),
        // "Will of the council — At the beginning of combat on your turn, if another Elf
        // entered the battlefield under your control this turn, starting with you, each
        // player votes for dominion or guidance. If dominion gets more votes, the Ring tempts
        // you, then you put a +1/+1 counter on your Ring-bearer. If guidance gets more votes
        // or the vote is tied, draw a card."
        ("Galadriel, Elven-Queen", |t, n| {
            use mtg_engine::kwa::ring::ring_bearer;
            cr!("701.38a", "701.54a", "608.2c");
            ruling!(
                "Galadriel, Elven-Queen",
                "Putting another Elf onto the battlefield during the beginning of combat step won't cause the ability to trigger."
            );
            *t = TestGame::new(3);
            // Galadriel herself, an opponent's Elf and a Bear entered.
            let c = etb(t, P0, n);
            etb(t, P1, "Llanowar Elves");
            let b = etb(t, P0, "Grizzly Bears");
            quiet(t, P0, COMBAT);
            etb(t, P0, "Llanowar Elves");
            t.settle();
            assert_eq!(t.stack_len(), 0, "too late");
            at(t, P1, Step::PrecombatMain);
            etb(t, P0, "Llanowar Elves");
            quiet(t, P1, COMBAT);
            quiet(t, P0, COMBAT);
            // Dominion 2, guidance 1.
            let voters = |t: &TestGame| -> Vec<PlayerId> {
                t.asked()
                    .into_iter()
                    .filter_map(|(p, d)| match d {
                        Decision::ChooseOption { options, .. } if options.len() == 2 => Some(p),
                        _ => None,
                    })
                    .collect()
            };
            next_main(t, P0);
            let e = etb(t, P0, "Llanowar Elves");
            let h = t.hand_size(P0);
            ruling!(
                "Galadriel, Elven-Queen",
                "In the case of non-secret voting, votes are cast in turn order"
            );
            option(t, P0, 0);
            option(t, P1, 1);
            option(t, P2, 0);
            t.answer_choose(P0, &[obj(b)]);
            at(t, P0, COMBAT);
            assert_eq!(voters(t), vec![P0, P1, P2]);
            offered_choice(t, &[obj(b), obj(c), obj(e)], &[]);
            assert_eq!(ring_bearer(&t.g, P0), Some(b), "the Ring tempts you");
            assert_eq!(p1s(t, &[b, c, e]), vec![1, 0, 0]);
            assert_eq!(t.hand_size(P0), h);
            // Guidance 2, dominion 1.
            next_main(t, P0);
            etb(t, P0, "Llanowar Elves");
            let e2 = etb(t, P0, "Llanowar Elves");
            let h = [P0, P1, P2].map(|p| t.hand_size(p));
            let k = choices(t);
            option(t, P0, 0);
            option(t, P1, 1);
            option(t, P2, 1);
            at(t, P0, COMBAT);
            let now = [P0, P1, P2].map(|p| t.hand_size(p));
            assert_eq!(now, [h[0] + 1, h[1], h[2]], "you draw a card");
            assert_eq!(p1s(t, &[b, c, e, e2]), vec![1, 0, 0, 0]);
            assert_eq!(choices(t), k, "the Ring doesn't tempt you");
            // A tie: a card and no Ring.
            let mut t = TestGame::new(2);
            t.battlefield(P0, n);
            etb(&mut t, P0, "Llanowar Elves");
            option(&mut t, P0, 0);
            option(&mut t, P1, 1);
            at(&mut t, P0, COMBAT);
            assert_eq!(t.hand_size(P0), 1);
            assert!(mtg_engine::kwa::ring::the_ring(&t.g, P0).is_none());
        }),
    ]);
}

#[test]
fn combat_counters_on_your_creatures() {
    cr!("603.2b", "122.1a", "115.1d");
    cases(&[
        // "At the beginning of combat on your turn, choose one — • Cloak a card from your
        // hand. • Put a +1/+1 counter on each colorless creature you control."
        ("Vannifar, Evolved Enigma", |t, n| {
            cr!("700.2b", "701.58a", "701.58b");
            ruling!(
                "Vannifar, Evolved Enigma",
                "To cloak a card, put it onto the battlefield face down."
            );
            ruling!(
                "Vannifar, Evolved Enigma",
                "Any time you have priority, you can turn a cloaked permanent you control face-up"
            );
            let c = t.battlefield(P0, n);
            let (b, _, ring) = board(t);
            let orn = t.battlefield(P0, "Ornithopter");
            let theirs = t.battlefield(P1, "Ornithopter");
            let g = t.hand(P0, "Hill Giant");
            let bolt = t.hand(P0, "Lightning Bolt");
            let theirs2 = t.hand(P1, "Hill Giant");
            modes(t, &[0]);
            t.answer_choose(P0, &[obj(g)]);
            at(t, P0, COMBAT);
            assert_eq!(last_modes(t), (vec![0, 1], 1, 1));
            offered_choice(t, &[obj(g), obj(bolt)], &[obj(theirs2)]);
            assert_eq!(hand_ids(t, P0), vec![bolt]);
            let g = t.g.current(g);
            assert!(t.on_battlefield(g) && t.obj(g).face_down);
            assert!(t.obj(g).chars.name.is_empty() && kw(t, g, K::Ward));
            assert_eq!(t.pt(g), (2, 2));
            assert_eq!(p1s(t, &[g, orn]), vec![0, 0], "one mode");
            // Ward {2}: P1 can't pay.
            cast_resolve(t, P1, "Lightning Bolt", &[obj(g)]);
            assert!(t.on_battlefield(g) && t.in_graveyard(P1, "Lightning Bolt"));
            assert_eq!(damage(t, g), 0);
            quiet(t, P1, COMBAT);
            assert_eq!(modes_asked(t), 1);
            // The cloaked card is colorless; so is Ornithopter.
            modes(t, &[1]);
            at(t, P0, COMBAT);
            assert_eq!(p1s(t, &[g, orn]), vec![1, 1]);
            assert_eq!(p1s(t, &[c, b, theirs, ring]), vec![0; 4]);
            assert!(is_in(t, bolt, Zone::Hand(P0)), "one mode");
            let lands = t.lands(P0, "Mountain", 4);
            special(t, SpecialAction::TurnFaceUp { obj: g });
            assert!(lands.iter().all(|l| tapped(t, *l)), "its mana cost");
            assert_eq!(t.obj(g).chars.name, "Hill Giant");
            assert_eq!(t.pt(g), (4, 4));
        }),
        // "At the beginning of combat on your turn, put a +1/+1 counter on each of up to two
        // target creatures you control."
        ("Zimone, Paradox Sculptor", |t, n| {
            cr!("115.6");
            let c = t.battlefield(P0, n);
            let (b, theirs, ring) = board(t);
            let b2 = t.battlefield(P0, "Grizzly Bears");
            t.answer_targets(P0, &[obj(b), obj(c)]);
            at(t, P0, COMBAT);
            offers_n(
                t,
                (0, 2),
                &[obj(b), obj(b2), obj(c)],
                &[obj(theirs), obj(ring)],
            );
            assert_eq!(p1s(t, &[b, c, b2]), vec![1, 1, 0]);
            quiet(t, P1, COMBAT);
            t.answer_targets(P0, &[obj(b2)]);
            at(t, P0, COMBAT);
            assert_eq!(p1s(t, &[b, c, b2]), vec![1, 1, 1], "one target");
            next_main(t, P0);
            t.answer_targets(P0, &[]);
            at(t, P0, COMBAT);
            assert_eq!(aimed(t), 3);
            assert_eq!(p1s(t, &[b, c, b2]), vec![1, 1, 1], "none");
        }),
        // "At the beginning of combat on your turn, put a +1/+1 counter on each of up to two
        // target creatures."
        ("Agent Bishop, Man in Black", |t, n| {
            cr!("115.6");
            let c = t.battlefield(P0, n);
            let (b, theirs, ring) = board(t);
            t.answer_targets(P0, &[obj(b), obj(theirs)]);
            at(t, P0, COMBAT);
            offers_n(t, (0, 2), &[obj(b), obj(theirs), obj(c)], &[obj(ring)]);
            assert_eq!(p1s(t, &[b, theirs, c]), vec![1, 1, 0]);
            quiet(t, P1, COMBAT);
            t.answer_targets(P0, &[]);
            at(t, P0, COMBAT);
            assert_eq!(aimed(t), 2);
            assert_eq!(p1s(t, &[b, theirs, c]), vec![1, 1, 0], "none");
        }),
        // "At the beginning of combat on your turn, put a +1/+1 counter on target creature
        // you control. It gains lifelink until end of turn."
        ("Rosa, Resolute White Mage", |t, n| {
            cr!("702.15b", "611.2a");
            let c = t.battlefield(P0, n);
            let (b, theirs, ring) = board(t);
            t.answer_targets(P0, &[obj(b)]);
            swing(t, P1, &[b, c]);
            offers(t, &[obj(b), obj(c)], &[obj(theirs), obj(ring)]);
            assert_eq!(p1s(t, &[b, c]), vec![1, 0]);
            assert_eq!((t.life(P0), t.life(P1)), (23, 15), "only its 3 damage");
            quiet(t, P1, COMBAT);
            assert!(!kw(t, b, K::Lifelink), "until end of turn");
            assert_eq!(p1(t, b), 1);
        }),
        // "At the beginning of combat on your turn, put a +1/+1 counter on target creature
        // you control. Then if that creature has three or more +1/+1 counters on it,
        // transform Hadana's Climb."
        ("Hadana's Climb // Winged Temple of Orazca", |t, n| {
            cr!("701.27a", "608.2c");
            let e = t.battlefield(P0, n);
            let (b, theirs, ring) = board(t);
            let big = t.battlefield(P0, "Grizzly Bears");
            plus(t, b, 1);
            plus(t, big, 5);
            t.g.add_counters(obj(b), "charge", 3, None);
            t.answer_targets(P0, &[obj(b)]);
            at(t, P0, COMBAT);
            offers(t, &[obj(b), obj(big)], &[obj(theirs), obj(ring)]);
            assert_eq!(p1s(t, &[b, big]), vec![2, 5]);
            assert_eq!(
                t.obj_now(e).chars.name,
                "Hadana's Climb",
                "two +1/+1 counters on it"
            );
            quiet(t, P1, COMBAT);
            t.answer_targets(P0, &[obj(b)]);
            at(t, P0, COMBAT);
            assert_eq!(p1(t, b), 3);
            let o = t.obj_now(e);
            assert_eq!(o.chars.name, "Winged Temple of Orazca");
            assert!(o.chars.is_land() && t.on_battlefield(e));
            next_main(t, P0);
            quiet(t, P0, COMBAT);
            // More than three.
            moves(t, e, Zone::Exile);
            let e = t.battlefield(P0, n);
            next_main(t, P0);
            t.answer_targets(P0, &[obj(big)]);
            at(t, P0, COMBAT);
            assert_eq!(p1(t, big), 6);
            assert_eq!(t.obj_now(e).chars.name, "Winged Temple of Orazca");
        }),
        // "At the beginning of combat on your turn, put a +1/+1 counter on target creature
        // you control. Then if that creature has toughness 6 or greater, transform this
        // enchantment."
        ("Dormant Grove // Gnarled Grovestrider", |t, n| {
            cr!("701.27a", "608.2c");
            let e = t.battlefield(P0, n);
            // 2/4, 5/4, and a 7/7 that isn't targeted.
            let ox = t.battlefield(P0, "Pillarfield Ox");
            let wurm = t.battlefield(P0, "Spined Wurm");
            let big = t.battlefield(P0, "Vorstclaw");
            let (_, theirs, ring) = board(t);
            t.answer_targets(P0, &[obj(wurm)]);
            at(t, P0, COMBAT);
            offers(t, &[obj(ox), obj(big)], &[obj(theirs), obj(ring)]);
            assert_eq!(t.pt(wurm), (6, 5));
            assert_eq!(t.obj_now(e).chars.name, "Dormant Grove", "power 6");
            quiet(t, P1, COMBAT);
            plus(t, ox, 1);
            t.answer_targets(P0, &[obj(ox)]);
            at(t, P0, COMBAT);
            assert_eq!(t.pt(ox), (4, 6));
            assert_eq!(t.obj_now(e).chars.name, "Gnarled Grovestrider");
            assert_eq!(t.pt(e), (3, 6));
            next_main(t, P0);
            quiet(t, P0, COMBAT);
            // Toughness 8.
            let e = t.battlefield(P0, n);
            next_main(t, P0);
            t.answer_targets(P0, &[obj(big)]);
            at(t, P0, COMBAT);
            assert_eq!(t.pt(big), (8, 8));
            assert_eq!(t.obj_now(e).chars.name, "Gnarled Grovestrider");
        }),
        // "Spiritual Leader — At the beginning of combat on your turn, put a +1/+1 counter on
        // target creature."
        ("Magus Lucea Kane", |t, n| {
            let c = t.battlefield(P0, n);
            let (b, theirs, ring) = board(t);
            t.answer_targets(P0, &[obj(theirs)]);
            at(t, P0, COMBAT);
            offers(t, &[obj(b), obj(theirs), obj(c)], &[obj(ring)]);
            assert_eq!(p1s(t, &[theirs, b, c]), vec![1, 0, 0]);
            quiet(t, P1, COMBAT);
        }),
        // "At the beginning of combat on your turn, put two +1/+1 counters on each creature
        // you control."
        ("Avabruck Caretaker // Hollowhenge Huntmaster", |t, n| {
            cr!("702.145b");
            let c = t.battlefield(P0, n);
            let (b, theirs, ring) = board(t);
            t.g.set_day(false);
            t.settle();
            assert_eq!(t.obj_now(c).chars.name, "Hollowhenge Huntmaster");
            at(t, P0, COMBAT);
            assert_eq!(aimed(t), 0, "no target");
            assert_eq!(p1s(t, &[c, b, theirs, ring]), vec![2, 2, 0, 0]);
            assert_eq!(t.pt(c), (8, 8));
            quiet(t, P1, COMBAT);
            at(t, P0, COMBAT);
            assert_eq!(p1s(t, &[c, b, theirs, ring]), vec![4, 4, 0, 0]);
        }),
        // "At the beginning of combat on your turn, you may remove a +1/+1 counter from this
        // creature. If you do, put a +1/+1 counter on each other creature you control."
        ("Guiding Hydra", |t, n| {
            cr!("118.12", "704.5f");
            let c = with_p1p1(t, P0, n, 2);
            let (b, theirs, ring) = board(t);
            let b2 = t.battlefield(P0, "Grizzly Bears");
            t.answer_yes(P0, false);
            at(t, P0, COMBAT);
            assert_eq!(asked_yes(t, P0), 1);
            assert_eq!(p1s(t, &[c, b, b2, theirs]), vec![2, 0, 0, 0], "declined");
            quiet(t, P1, COMBAT);
            t.answer_yes(P0, true);
            at(t, P0, COMBAT);
            assert_eq!(p1s(t, &[c, b, b2, theirs, ring]), vec![1, 1, 1, 0, 0]);
            // Its last counter: a 1/0 dies, after the others got theirs.
            next_main(t, P0);
            t.answer_yes(P0, true);
            at(t, P0, COMBAT);
            assert!(t.in_graveyard(P0, n));
            assert_eq!(p1s(t, &[b, b2]), vec![2, 2]);
            // Without a +1/+1 counter to remove (kept alive by an Anthem): "if you do" fails.
            t.battlefield(P0, "Glorious Anthem");
            let c = t.battlefield(P0, n);
            t.g.add_counters(obj(c), "charge", 1, None);
            next_main(t, P0);
            t.answer_yes(P0, true);
            at(t, P0, COMBAT);
            assert_eq!(p1s(t, &[c, b, b2]), vec![0, 2, 2]);
            assert_eq!(t.counters(c, "charge"), 1);
        }),
    ]);
}

#[test]
fn counters_at_the_second_main_phase() {
    cr!("603.2b", "603.4", "122.1a", "608.2a");
    const MAIN2: Step = Step::PostcombatMain;
    cases(&[
        // "Survival — At the beginning of your second main phase, if this creature is tapped,
        // put a +1/+1 counter on target creature."
        ("Shrewd Storyteller", |t, n| {
            let c = t.battlefield(P0, n);
            let (b, theirs, ring) = board(t);
            quiet(t, P0, MAIN2);
            tap(t, c);
            quiet(t, P1, MAIN2);
            // Untapped in the untap step; tapped as the first main phase begins.
            t.advance_to(P0, Step::Upkeep);
            assert!(!tapped(t, c));
            tap(t, c);
            quiet(t, P0, Step::PrecombatMain);
            t.answer_targets(P0, &[obj(theirs)]);
            trigger_at(t, P0, MAIN2, 1);
            offers(t, &[obj(b), obj(theirs), obj(c)], &[obj(ring)]);
            t.resolve_all();
            assert_eq!(p1s(t, &[theirs, b, c]), vec![1, 0, 0]);
            next_main(t, P0);
            tap(t, c);
            t.answer_targets(P0, &[obj(b)]);
            trigger_at(t, P0, MAIN2, 1);
            untap(t, c);
            t.resolve_all();
            assert_eq!(p1(t, b), 0, "untapped as it resolves");
        }),
        // "Survival — At the beginning of your second main phase, if this creature is tapped,
        // put a flying, lifelink, or +1/+1 counter on it."
        ("Reluctant Role Model", |t, n| {
            cr!("122.1b", "608.2d");
            ruling!(
                "Reluctant Role Model",
                "If a creature with a survival ability isn't tapped when your second main phase begins, the ability won't trigger at all."
            );
            let c = t.battlefield(P0, n);
            quiet(t, P0, MAIN2);
            tap(t, c);
            t.settle();
            assert_eq!(t.stack_len(), 0, "tapped too late");
            quiet(t, P1, MAIN2);
            let kinds = ["flying", "lifelink", "+1/+1"];
            for (i, k) in kinds.iter().enumerate() {
                next_main(t, P0);
                tap(t, c);
                option(t, P0, i);
                trigger_at(t, P0, MAIN2, 1);
                t.resolve_all();
                assert_eq!(last_options(t).len(), 3, "one of three kinds");
                assert_eq!(t.counters(c, k), 1, "{k}");
                let all: u32 = kinds.iter().map(|k| t.counters(c, k)).sum();
                assert_eq!(all, i as u32 + 1, "one counter");
            }
            assert!(kw(t, c, K::Flying) && kw(t, c, K::Lifelink));
            assert_eq!(t.pt(c), (3, 3));
            ruling!(
                "Reluctant Role Model",
                "that creature is untapped when the ability begins to resolve, that ability won't do anything"
            );
            next_main(t, P0);
            tap(t, c);
            option(t, P0, 2);
            trigger_at(t, P0, MAIN2, 1);
            untap(t, c);
            t.resolve_all();
            assert_eq!(p1(t, c), 1);
        }),
    ]);
}
