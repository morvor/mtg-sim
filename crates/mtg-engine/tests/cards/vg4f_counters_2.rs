//! Structure-coverage tests (item `verified-gap-4`): triggered abilities about +1/+1
//! counters that trigger at the beginning of an end step or an upkeep. Each case provokes
//! its trigger, checks the counters and every rider exactly, and provokes a near miss for
//! every qualifier; every "may" is declined once and every target restriction gets a decoy.

use super::vg4f_common::*;
use mtg_engine::*;

const END: Step = Step::End;
const UPKEEP: Step = Step::Upkeep;

#[test]
fn counters_at_an_end_step() {
    cr!("603.2b", "122.1a");
    cases(&[
        // "Morbid — At the beginning of each end step, if a creature died this turn, put a
        // +1/+1 counter on this creature."
        ("Vashta Nerada", |t, n| {
            cr!("603.4", "700.4");
            let c = t.battlefield(P0, n);
            let (b, theirs, ring) = board(t);
            kill(t, ring);
            moves(t, b, Zone::Exile);
            quiet(t, P0, END);
            at(t, P1, Step::PrecombatMain);
            kill(t, theirs);
            trigger_at(t, P1, END, 1);
            t.resolve_all();
            assert_eq!(p1(t, c), 1, "each end step, any creature");
            quiet(t, P0, END);
            next_main(t, P0);
            let b = t.battlefield(P0, "Grizzly Bears");
            kill(t, b);
            at(t, P0, END);
            assert_eq!(p1(t, c), 2);
        }),
        // "At the beginning of each end step, put X +1/+1 counters on each creature you
        // control, where X is the number of creatures that died under your control this
        // turn."
        ("Priest of the Crossing", |t, n| {
            cr!("608.2i", "700.4");
            let c = t.battlefield(P0, n);
            let (b, theirs, ring) = board(t);
            let land = t.battlefield(P0, "Wastes");
            // Two died under P0's control (one of them P1's card), three under P1's (one of
            // them P0's card); an artifact doesn't count.
            let mine = t.battlefield(P0, "Hill Giant");
            let borrowed = t.battlefield(P1, "Hill Giant");
            give(t, borrowed, P0);
            let lent = t.battlefield(P0, "Hill Giant");
            give(t, lent, P1);
            for x in [mine, borrowed, lent, ring] {
                kill(t, x);
            }
            for _ in 0..2 {
                let x = t.battlefield(P1, "Hill Giant");
                kill(t, x);
            }
            one_at(t, P0, END);
            assert_eq!(p1s(t, &[c, b, theirs, land]), vec![2, 2, 0, 0]);
            at(t, P1, Step::PrecombatMain);
            let x = t.battlefield(P0, "Hill Giant");
            kill(t, x);
            at(t, P1, END);
            assert_eq!(p1s(t, &[c, b, theirs]), vec![3, 3, 0], "each end step");
            at(t, P0, END);
            assert_eq!(p1s(t, &[c, b, theirs]), vec![3, 3, 0], "none this turn");
        }),
        // "At the beginning of your end step, if a permanent you controlled left the
        // battlefield this turn, put a +1/+1 counter on each tapped creature you control,
        // then untap them."
        ("Lulu, Loyal Hollyphant", |t, n| {
            cr!("603.4", "701.26b");
            let c = t.battlefield(P0, n);
            let (b, theirs, ring) = board(t);
            let up = t.battlefield(P0, "Grizzly Bears");
            for x in [b, theirs, ring] {
                tap(t, x);
            }
            // P0's own card leaves under P1's control, and P1's Wastes.
            let lent = t.battlefield(P0, "Wastes");
            give(t, lent, P1);
            moves(t, lent, Zone::Exile);
            quiet(t, P0, END);
            at(t, P1, Step::PrecombatMain);
            let land = t.battlefield(P0, "Wastes");
            moves(t, land, Zone::Hand(P0));
            quiet(t, P1, END);
            quiet(t, P0, END);
            next_main(t, P0);
            let land = t.battlefield(P0, "Wastes");
            for x in [b, theirs, ring] {
                tap(t, x);
            }
            moves(t, land, Zone::Hand(P0));
            trigger_at(t, P0, END, 1);
            t.resolve_all();
            assert_eq!(p1s(t, &[b, up, c, theirs, ring]), vec![1, 0, 0, 0, 0]);
            assert!(!tapped(t, b), "then untap them");
            assert!(tapped(t, theirs) && tapped(t, ring), "nothing else");
        }),
        // "Coven — At the beginning of your end step, if you control three or more creatures
        // with different powers, put a +1/+1 counter on target creature you control."
        ("Contortionist Troupe", |t, n| {
            cr!("603.4", "115.1d", "608.2a");
            let c = with_p1p1(t, P0, n, 1);
            let (b, _, ring) = board(t);
            t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Hill Giant");
            // Powers 1, 2 and 2 (and an opponent's 3).
            quiet(t, P0, END);
            let g = t.battlefield(P0, "Hill Giant");
            quiet(t, P1, END);
            t.answer_targets(P0, &[obj(b)]);
            trigger_at(t, P0, END, 1);
            offers(t, &[obj(b), obj(c), obj(g)], &[obj(theirs), obj(ring)]);
            t.resolve_all();
            assert_eq!(p1s(t, &[b, c, g]), vec![1, 1, 0]);
            ruling!(
                "Contortionist Troupe",
                "at the time the ability triggers and at the time the ability tries to resolve"
            );
            // Powers 1, 2, 3 and 3: the 1 leaves in response.
            next_main(t, P0);
            t.answer_targets(P0, &[obj(b)]);
            trigger_at(t, P0, END, 1);
            moves(t, c, Zone::Exile);
            assert_eq!((p1(t, b), t.stack_len()), (1, 0));
            // Four different powers: 1, 2, 3 and 6.
            with_p1p1(t, P0, n, 1);
            t.battlefield(P0, "Craw Wurm");
            next_main(t, P0);
            t.answer_targets(P0, &[obj(b)]);
            one_at(t, P0, END);
            assert_eq!(p1(t, b), 2);
        }),
        // "At the beginning of your end step, if you have the initiative, put a +1/+1 counter
        // on this creature."
        ("Passageway Seer", |t, n| {
            cr!("603.4", "727.1", "727.3");
            ruling!(
                "Passageway Seer",
                "There is no initiative in a game until an effect instructs a player to take the initiative."
            );
            let c = t.battlefield(P0, n);
            quiet(t, P0, END);
            let c2 = {
                next_main(t, P0);
                moves(t, c, Zone::Exile);
                // "When this creature enters, you take the initiative."
                etb(t, P0, n)
            };
            assert_eq!(t.g.initiative, Some(P0));
            at(t, P0, END);
            assert_eq!((p1(t, c2), t.pt(c2)), (1, (3, 3)));
            quiet(t, P1, END);
            // P1's own Passageway Seer: P1 has the initiative now, and P0 doesn't.
            etb(t, P1, n);
            assert_eq!(t.g.initiative, Some(P1));
            quiet(t, P0, END);
            // The initiative is lost with the ability on the stack.
            let mut t = TestGame::new(2);
            let c = etb(&mut t, P0, n);
            trigger_at(&mut t, P0, END, 1);
            t.g.initiative = Some(P1);
            t.resolve_all();
            assert_eq!(p1(&t, c), 0);
        }),
        // "At the beginning of your end step, put a +1/+1 counter on each creature you
        // control. Untap those creatures."
        ("Virtue of Loyalty // Ardenvale Fealty", |t, n| {
            cr!("701.26b");
            t.battlefield(P0, n);
            let (b, theirs, ring) = board(t);
            let up = t.battlefield(P0, "Grizzly Bears");
            for x in [b, theirs, ring] {
                tap(t, x);
            }
            one_at(t, P0, END);
            assert_eq!(p1s(t, &[b, up, theirs, ring]), vec![1, 1, 0, 0]);
            assert!(!tapped(t, b) && !tapped(t, up));
            assert!(tapped(t, theirs) && tapped(t, ring));
            quiet(t, P1, END);
            at(t, P0, END);
            assert_eq!(p1s(t, &[b, up, theirs]), vec![2, 2, 0]);
        }),
        // "Allies — At the beginning of your end step, put a +1/+1 counter on each of up to
        // two other target legendary creatures."
        ("Cleopatra, Exiled Pharaoh", |t, n| {
            cr!("115.1d", "115.6");
            let c = t.battlefield(P0, n);
            let (b, _, _) = board(t);
            let dog = t.battlefield(P0, "Isamaru, Hound of Konda");
            let theirs = t.battlefield(P1, "Isamaru, Hound of Konda");
            t.battlefield(P1, "Yoshimaru, Ever Faithful");
            let mox = t.battlefield(P0, "Mox Amber");
            t.answer_targets(P0, &[obj(dog), obj(theirs)]);
            one_at(t, P0, END);
            offers_n(
                t,
                (0, 2),
                &[obj(dog), obj(theirs)],
                &[obj(c), obj(b), obj(mox)],
            );
            assert_eq!(p1s(t, &[dog, theirs, c]), vec![1, 1, 0]);
            quiet(t, P1, END);
            t.answer_targets(P0, &[obj(dog)]);
            at(t, P0, END);
            assert_eq!(p1s(t, &[dog, theirs, c]), vec![2, 1, 0], "one target");
            next_main(t, P0);
            t.answer_targets(P0, &[]);
            at(t, P0, END);
            assert_eq!(aimed(t), 3);
            assert_eq!(p1s(t, &[dog, theirs, c]), vec![2, 1, 0], "none");
        }),
        // "At the beginning of your end step, put a +1/+1 counter on target creature you
        // control. Then if that creature has power 7 or greater, this creature becomes
        // prepared."
        ("Yavimaya Bloomsage // Channel", |t, n| {
            cr!("608.2c", "723.3a", "723.3c");
            ruling!(
                "Yavimaya Bloomsage // Channel",
                "that creature's controller creates a copy of that creature's prepare spell in exile"
            );
            let c = t.battlefield(P0, n);
            let (_, theirs, ring) = board(t);
            // 5/4, and a 7/7 that isn't targeted.
            let w = t.battlefield(P0, "Spined Wurm");
            let big = t.battlefield(P0, "Vorstclaw");
            t.answer_targets(P0, &[obj(w)]);
            one_at(t, P0, END);
            offers(t, &[obj(w), obj(big), obj(c)], &[obj(theirs), obj(ring)]);
            assert_eq!((t.pt(w), p1(t, c)), ((6, 5), 0));
            assert!(t.obj_now(c).prepared.is_none(), "power 6");
            quiet(t, P1, END);
            t.answer_targets(P0, &[obj(w)]);
            at(t, P0, END);
            assert_eq!(t.pt(w), (7, 6));
            let copy = t.obj_now(c).prepared.expect("prepared");
            let o = t.obj_now(copy);
            assert_eq!((o.chars.name.as_str(), o.zone), ("Channel", Zone::Exile));
            assert!(o.chars.is(CardType::Sorcery));
            // Power 8.
            moves(t, c, Zone::Exile);
            let c = t.battlefield(P0, n);
            next_main(t, P0);
            t.answer_targets(P0, &[obj(big)]);
            at(t, P0, END);
            assert_eq!(t.pt(big), (8, 8));
            assert!(t.obj_now(c).prepared.is_some());
        }),
        // "At the beginning of your end step, put a number of +1/+1 counters on up to one
        // other target creature you control equal to the amount of life you gained this turn.
        // Return up to one target creature card with mana value less than or equal to the
        // amount of life you lost this turn from your graveyard to the battlefield."
        ("Betor, Ancestor's Voice", |t, n| {
            cr!("115.6", "119.3", "608.2i");
            let c = t.battlefield(P0, n);
            let (b, theirs, ring) = board(t);
            let g = t.battlefield(P0, "Hill Giant");
            let bears = t.graveyard(P0, "Grizzly Bears");
            let mem = t.graveyard(P0, "Memnite");
            let courser = t.graveyard(P0, "Centaur Courser");
            let sol = t.graveyard(P0, "Sol Ring");
            let other = t.graveyard(P1, "Grizzly Bears");
            // P0 gains 4 and loses 2; P1 gains 1 and loses 5.
            t.g.gain_life(P0, 1);
            t.g.gain_life(P0, 3);
            t.g.lose_life(P0, 2);
            t.g.gain_life(P1, 1);
            t.g.lose_life(P1, 5);
            t.answer_targets(P0, &[obj(b)]);
            t.answer_targets(P0, &[obj(bears)]);
            one_at(t, P0, END);
            let k = target_choices(t, P0);
            assert_eq!(bounds(t), vec![(0, 1); 2], "up to one of each");
            among(
                t,
                &k[0],
                &[obj(b), obj(g)],
                &[obj(c), obj(theirs), obj(ring)],
            );
            among(
                t,
                &k[1],
                &[obj(bears), obj(mem)],
                &[obj(courser), obj(sol), obj(other)],
            );
            assert_eq!(p1s(t, &[b, c, bears]), vec![4, 0, 0]);
            assert!(plain(t, bears));
            assert_eq!(t.obj_now(bears).controller, P0);
            quiet(t, P1, END);
            // Neither, though P0 gained 2 life and lost 3 this turn.
            next_main(t, P0);
            t.g.gain_life(P0, 2);
            t.g.lose_life(P0, 3);
            t.answer_targets(P0, &[]);
            t.answer_targets(P0, &[]);
            at(t, P0, END);
            assert_eq!(aimed(t), 4);
            assert_eq!(p1s(t, &[b, c, bears]), vec![4, 0, 0]);
            assert_eq!(t.zone(courser), Zone::Graveyard(P0));
            next_main(t, P0);
            t.g.lose_life(P0, 3);
            t.answer_targets(P0, &[obj(b)]);
            t.answer_targets(P0, &[obj(courser)]);
            at(t, P0, END);
            assert_eq!(p1(t, b), 4, "no life gained this turn");
            assert!(t.on_battlefield(courser), "mana value 3, 3 life lost");
            assert_eq!(t.life(P0), 18);
        }),
        // "At the beginning of your end step, you may return another creature you control to
        // its owner's hand, then put a number of +1/+1 counters equal to that creature's
        // power on this creature."
        ("First Responder", |t, n| {
            cr!("603.5", "608.2d", "608.2h");
            let c = t.battlefield(P0, n);
            let (b, theirs, ring) = board(t);
            let g = t.battlefield(P1, "Hill Giant");
            give(t, g, P0);
            plus(t, g, 1);
            t.answer_yes(P0, false);
            one_at(t, P0, END);
            assert_eq!(asked_yes(t, P0), 1);
            assert_eq!(p1(t, c), 0, "declined");
            assert!(t.on_battlefield(b) && t.on_battlefield(g));
            quiet(t, P1, END);
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[obj(g)]);
            at(t, P0, END);
            offered_choice(t, &[obj(b), obj(g)], &[obj(c), obj(theirs), obj(ring)]);
            assert_eq!(t.zone(g), Zone::Hand(P1), "its owner's hand");
            assert!(t.on_battlefield(b));
            assert_eq!(p1(t, c), 4, "its power with a counter");
        }),
    ]);
}

#[test]
fn counters_at_each_or_your_upkeep() {
    cr!("603.2b", "122.1a");
    cases(&[
        // "At the beginning of each player's upkeep, that player draws a card for each +1/+1
        // counter on this creature."
        ("Walking Archive", |t, n| {
            cr!("121.1", "608.2h");
            let c = t.battlefield(P0, n);
            at(t, P1, UPKEEP);
            assert_eq!((t.hand_size(P0), t.hand_size(P1)), (0, 0), "no counter");
            plus(t, c, 2);
            at(t, P0, UPKEEP);
            // P1 drew for their turn.
            assert_eq!((t.hand_size(P0), t.hand_size(P1)), (2, 1));
            trigger_at(t, P1, UPKEEP, 1);
            let h = t.hand_size(P0);
            // Counted as it resolves.
            t.g.add_counters(obj(c), "+1/+1", 1, None);
            t.g.add_counters(obj(c), "charge", 1, None);
            t.resolve_all();
            assert_eq!((t.hand_size(P0), t.hand_size(P1)), (h, 4), "that player");
        }),
        // Aang, Master of Elements: "At the beginning of each upkeep, you may transform Aang,
        // Master of Elements. If you do, you gain 4 life, draw four cards, put four +1/+1
        // counters on him, and he deals 4 damage to each opponent."
        ("Avatar Aang // Aang, Master of Elements", |t, n| {
            cr!("118.12", "701.27a", "701.27c", "120.3a");
            *t = TestGame::new(3);
            let c = back_face(t, P0, n);
            assert_eq!(t.pt(c), (6, 6));
            t.answer_yes(P0, false);
            one_at(t, P1, UPKEEP);
            assert_eq!(asked_yes(t, P0), 1);
            assert_eq!((lives(t), p1(t, c)), (vec![20, 20, 20], 0), "declined");
            assert_eq!(t.obj_now(c).chars.name, "Aang, Master of Elements");
            t.answer_yes(P0, true);
            at(t, P2, UPKEEP);
            assert_eq!(t.obj_now(c).chars.name, "Avatar Aang");
            assert_eq!((p1(t, c), t.pt(c)), (4, (8, 8)));
            assert_eq!(lives(t), vec![24, 16, 16]);
            assert_eq!((t.hand_size(P0), t.hand_size(P2)), (4, 0));
            quiet(t, P0, UPKEEP);
            // Your own upkeep, too.
            let mut t = TestGame::new(2);
            let c = back_face(&mut t, P0, n);
            t.answer_yes(P0, false);
            one_at(&mut t, P1, UPKEEP);
            t.answer_yes(P0, true);
            one_at(&mut t, P0, UPKEEP);
            assert_eq!((p1(&t, c), lives(&t)), (4, vec![24, 16]));
        }),
        // "At the beginning of your upkeep, choose one — • Put a +1/+1 counter on target
        // artifact creature. • Put a charge counter on target noncreature artifact."
        ("Energy Chamber", |t, n| {
            cr!("700.2b", "700.2c", "115.1d");
            let e = t.battlefield(P0, n);
            let (b, _, ring) = board(t);
            let orn = t.battlefield(P0, "Ornithopter");
            let theirs = t.battlefield(P1, "Ornithopter");
            let r2 = t.battlefield(P1, "Sol Ring");
            let land = t.battlefield(P0, "Wastes");
            quiet(t, P1, UPKEEP);
            modes(t, &[0]);
            t.answer_targets(P0, &[obj(theirs)]);
            at(t, P0, UPKEEP);
            assert_eq!(last_modes(t), (vec![0, 1], 1, 1));
            offers(t, &[obj(orn), obj(theirs)], &[obj(b), obj(ring), obj(e)]);
            assert_eq!(p1s(t, &[theirs, orn]), vec![1, 0]);
            next_turn(t);
            modes(t, &[1]);
            t.answer_targets(P0, &[obj(ring)]);
            at(t, P0, UPKEEP);
            offers(
                t,
                &[obj(ring), obj(r2), obj(e)],
                &[obj(b), obj(orn), obj(theirs), obj(land)],
            );
            assert_eq!((t.counters(ring, "charge"), p1(t, ring)), (1, 0));
            assert_eq!((t.counters(r2, "charge"), aimed(t)), (0, 2));
        }),
        // "At the beginning of your upkeep, double the number of +1/+1 counters on each Gamma
        // creature you control."
        ("Hulk, Strongest There Is", |t, n| {
            cr!("701.10e");
            // "Hulk enters with a +1/+1 counter on him."
            let c = etb(t, P0, n);
            assert_eq!(p1(t, c), 1);
            let (b, _, _) = board(t);
            let g = t.battlefield(P0, "Gamma Grotesque");
            let bare = t.battlefield(P0, "Gamma Grotesque");
            let theirs = t.battlefield(P1, "Gamma Grotesque");
            plus(t, g, 3);
            plus(t, b, 2);
            plus(t, theirs, 2);
            t.g.add_counters(obj(g), "charge", 1, None);
            quiet(t, P1, UPKEEP);
            one_at(t, P0, UPKEEP);
            assert_eq!(p1s(t, &[c, g, bare]), vec![2, 6, 0]);
            assert_eq!(p1s(t, &[b, theirs]), vec![2, 2], "a Gamma, yours");
            assert_eq!(t.counters(g, "charge"), 1, "+1/+1 counters only");
        }),
        // "At the beginning of your upkeep, if this creature has one or more +1/+1 counters on
        // it, you may remove a +1/+1 counter from it. If you do, draw a card."
        ("Ingenious Prodigy", |t, n| {
            cr!("603.4", "118.12", "121.1");
            let c = with_p1p1(t, P0, n, 2);
            quiet(t, P1, UPKEEP);
            t.answer_yes(P0, true);
            at(t, P0, UPKEEP);
            assert_eq!((p1(t, c), t.hand_size(P0)), (1, 1));
            assert_eq!(t.hand_size(P1), 1, "its draw step's card");
            next_turn(t);
            t.advance_to(P0, UPKEEP);
            let h = t.hand_size(P0);
            t.answer_yes(P0, false);
            t.resolve_all();
            assert_eq!(asked_yes(t, P0), 2);
            assert_eq!((p1(t, c), t.hand_size(P0)), (1, h), "declined");
            // The last counter is gone as the ability resolves.
            next_turn(t);
            trigger_at(t, P0, UPKEEP, 1);
            let h = t.hand_size(P0);
            t.g.remove_counters(obj(c), "+1/+1", 1);
            t.answer_yes(P0, true);
            t.resolve_all();
            assert_eq!((asked_yes(t, P0), t.hand_size(P0)), (2, h));
            t.clear_answers();
            next_turn(t);
            quiet(t, P0, UPKEEP);
        }),
        // "At the beginning of your upkeep, put a +1/+1 counter on each creature you control
        // with modular."
        ("Arcbound Overseer", |t, n| {
            cr!("702.43a");
            let c = with_p1p1(t, P0, n, 6);
            let (b, _, _) = board(t);
            let w = with_p1p1(t, P0, "Arcbound Worker", 1);
            let orn = t.battlefield(P0, "Ornithopter");
            // An artifact land with modular 1.
            let depot = with_p1p1(t, P0, "Power Depot", 1);
            let theirs = with_p1p1(t, P1, "Arcbound Worker", 1);
            quiet(t, P1, UPKEEP);
            one_at(t, P0, UPKEEP);
            assert_eq!(p1s(t, &[c, w]), vec![7, 2]);
            assert_eq!(p1s(t, &[orn, b, depot, theirs]), vec![0, 0, 1, 1]);
        }),
        // "At the beginning of your upkeep, put a +1/+1 counter on each other creature you
        // control."
        ("Victory's Envoy", |t, n| {
            let c = t.battlefield(P0, n);
            let (b, theirs, ring) = board(t);
            let b2 = t.battlefield(P0, "Hill Giant");
            quiet(t, P1, UPKEEP);
            one_at(t, P0, UPKEEP);
            assert_eq!(p1s(t, &[b, b2]), vec![1, 1]);
            assert_eq!(p1s(t, &[c, theirs, ring]), vec![0, 0, 0]);
        }),
        // "At the beginning of your upkeep, return up to two target creature cards with power
        // 2 or less from your graveyard to the battlefield. Put a +1/+1 counter on each of
        // those creatures."
        ("Smile at Death", |t, n| {
            cr!("115.6", "115.1d");
            t.battlefield(P0, n);
            let (b, _, _) = board(t);
            let bears = t.graveyard(P0, "Grizzly Bears");
            let mem = t.graveyard(P0, "Memnite");
            // A 2/4 with mana value 4 and a 3/1 with mana value 2.
            let ox = t.graveyard(P0, "Pillarfield Ox");
            let blade = t.graveyard(P0, "Blade of the Sixth Pride");
            let ring = t.graveyard(P0, "Sol Ring");
            // A 2/3 Vehicle card.
            let skiff = t.graveyard(P0, "Sky Skiff");
            let theirs = t.graveyard(P1, "Grizzly Bears");
            quiet(t, P1, UPKEEP);
            t.answer_targets(P0, &[obj(bears), obj(mem)]);
            at(t, P0, UPKEEP);
            offers_n(
                t,
                (0, 2),
                &[obj(bears), obj(mem), obj(ox)],
                &[obj(blade), obj(ring), obj(skiff), obj(theirs), obj(b)],
            );
            assert_eq!((t.pt(bears), t.pt(mem)), ((3, 3), (2, 2)));
            assert_eq!(p1s(t, &[bears, mem, b]), vec![1, 1, 0]);
            assert!(plain(t, bears) && plain(t, mem));
            next_turn(t);
            let elf = t.graveyard(P0, "Llanowar Elves");
            t.answer_targets(P0, &[]);
            at(t, P0, UPKEEP);
            assert_eq!(aimed(t), 2);
            assert_eq!(t.zone(elf), Zone::Graveyard(P0), "up to two");
        }),
        // "At the beginning of your upkeep, you may exile a land card from your graveyard. If
        // you do, put a +1/+1 counter on target creature."
        ("Forgotten Harvest", |t, n| {
            cr!("118.12", "115.1d");
            t.battlefield(P0, n);
            let (b, theirs, ring) = board(t);
            let f = t.graveyard(P0, "Forest");
            let w = t.graveyard(P0, "Wastes");
            let c = t.graveyard(P0, "Grizzly Bears");
            let f2 = t.graveyard(P1, "Forest");
            quiet(t, P1, UPKEEP);
            t.answer_targets(P0, &[obj(theirs)]);
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[obj(w)]);
            at(t, P0, UPKEEP);
            offers(t, &[obj(b), obj(theirs)], &[obj(ring)]);
            offered_choice(t, &[obj(f), obj(w)], &[obj(c), obj(f2)]);
            assert_eq!((t.zone(w), t.zone(f)), (Zone::Exile, Zone::Graveyard(P0)));
            assert_eq!(p1s(t, &[theirs, b]), vec![1, 0]);
            next_turn(t);
            t.answer_targets(P0, &[obj(b)]);
            t.answer_yes(P0, false);
            at(t, P0, UPKEEP);
            t.clear_answers();
            assert_eq!((asked_yes(t, P0), p1(t, b)), (2, 0), "declined");
            assert_eq!(t.zone(f), Zone::Graveyard(P0));
            // No land card to exile.
            moves(t, f, Zone::Hand(P0));
            next_turn(t);
            t.answer_targets(P0, &[obj(b)]);
            t.answer_yes(P0, true);
            at(t, P0, UPKEEP);
            assert_eq!(p1(t, b), 0);
        }),
        // "At the beginning of your upkeep, you may flip a coin. If you win the flip, put a
        // +1/+1 counter on this creature. If you lose the flip, remove a +1/+1 counter from
        // this creature."
        ("Chaotic Goo", |t, n| {
            cr!("603.5", "705.2");
            // "This creature enters with three +1/+1 counters on it."
            let c = etb(t, P0, n);
            assert_eq!(p1(t, c), 3);
            quiet(t, P1, UPKEEP);
            let flips = |t: &TestGame| {
                t.g.turn_events
                    .iter()
                    .filter(|e| matches!(e, Event::CoinFlipped { player: P0, .. }))
                    .count()
            };
            // P0 calls heads (option 0): heads wins, tails loses.
            t.answer_yes(P0, true);
            option(t, P0, 0);
            t.g.dice.loaded_coins.push_back(true);
            at(t, P0, UPKEEP);
            assert_eq!((flips(t), p1(t, c)), (1, 4), "won");
            next_turn(t);
            t.answer_yes(P0, true);
            option(t, P0, 0);
            t.g.dice.loaded_coins.push_back(false);
            at(t, P0, UPKEEP);
            assert_eq!((flips(t), p1(t, c)), (1, 3), "lost");
            next_turn(t);
            t.answer_yes(P0, false);
            at(t, P0, UPKEEP);
            assert_eq!((flips(t), p1(t, c)), (0, 3), "declined");
            assert_eq!(asked_yes(t, P0), 3);
        }),
        // "At the beginning of your upkeep, you may pay 1 life. If you do, draw a card and put
        // a +1/+1 counter on Seymour Flux."
        ("Seymour Flux", |t, n| {
            cr!("118.12", "119.4", "121.1");
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            quiet(t, P1, UPKEEP);
            t.answer_yes(P0, true);
            at(t, P0, UPKEEP);
            assert_eq!((t.life(P0), t.hand_size(P0)), (19, 1));
            assert_eq!(t.hand_size(P1), 1, "its draw step's card");
            assert_eq!(p1s(t, &[c, b]), vec![1, 0]);
            next_turn(t);
            t.advance_to(P0, UPKEEP);
            let h = t.hand_size(P0);
            t.answer_yes(P0, false);
            t.resolve_all();
            assert_eq!(asked_yes(t, P0), 2);
            assert_eq!((t.life(P0), t.hand_size(P0), p1(t, c)), (19, h, 1));
        }),
        // "At the beginning of your upkeep, you may remove a +1/+1 counter from this creature.
        // If you don't, sacrifice this creature and it deals damage equal to the number of
        // +1/+1 counters on it to each creature without flying and each player."
        ("Magmasaur", |t, n| {
            cr!("118.12", "701.21a", "608.2h", "120.3a", "120.3e");
            // "This creature enters with five +1/+1 counters on it."
            let c = etb(t, P0, n);
            let mine = t.battlefield(P0, "Vorstclaw");
            let theirs = t.battlefield(P1, "Wall of Stone");
            let b = t.battlefield(P1, "Grizzly Bears");
            let flier = t.battlefield(P1, "Air Elemental");
            let jace = t.battlefield(P1, "Jace Beleren");
            quiet(t, P1, UPKEEP);
            t.answer_yes(P0, true);
            at(t, P0, UPKEEP);
            assert_eq!((p1(t, c), t.on_battlefield(c)), (4, true));
            assert_eq!(lives(t), vec![20, 20]);
            next_turn(t);
            t.answer_yes(P0, false);
            at(t, P0, UPKEEP);
            assert_eq!(asked_yes(t, P0), 2);
            let gone =
                t.g.turn_events
                    .iter()
                    .any(|e| matches!(e, Event::Sacrificed { obj, player: P0 } if *obj == c));
            assert!(gone && t.in_graveyard(P0, n), "sacrificed");
            assert_eq!((damage(t, mine), damage(t, theirs)), (4, 4));
            assert!(!t.on_battlefield(b));
            assert!(t.on_battlefield(flier), "it has flying");
            assert_eq!(damage(t, flier), 0);
            assert!(t.on_battlefield(jace), "3 loyalty");
            assert_eq!(lives(t), vec![16, 16]);
        }),
    ]);
}
