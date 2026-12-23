//! Structure-coverage tests (item `verified-gap-4`): triggered abilities about +1/+1
//! counters of Saga chapters, Attractions, cycling, unlocked doors, dying creatures and
//! creatures that enter. Each case provokes its trigger, checks the counters and every rider
//! exactly, and provokes a near miss for every qualifier; every "may" is declined once and
//! every target restriction gets a decoy.

use super::vg4f_common::*;
use mtg_engine::*;

#[test]
fn counters_from_sagas_visits_cycling_and_doors() {
    cr!("122.1a");
    cases(&[
        // "I, II — Put a +1/+1 counter on target creature or Vehicle you control. It gains
        // vigilance until end of turn."
        (
            "Tales of Master Seshiro // Seshiro's Living Legacy",
            |t, n| {
                cr!("715.2b", "702.20b", "115.1d");
                let (b, theirs, ring) = board(t);
                let copter = t.battlefield(P0, "Smuggler's Copter");
                let tv = t.battlefield(P1, "Smuggler's Copter");
                t.answer_targets(P0, &[obj(copter)]);
                let s = cast_resolve(t, P0, n, &[]);
                let s = t.g.current(s);
                t.resolve_all();
                offers(
                    t,
                    &[obj(b), obj(copter)],
                    &[obj(theirs), obj(tv), obj(ring), obj(s)],
                );
                assert_eq!(p1s(t, &[copter, b]), vec![1, 0]);
                assert!(kw(t, copter, K::Vigilance) && !kw(t, b, K::Vigilance));
                t.answer_targets(P0, &[obj(b)]);
                next_main(t, P0);
                assert_eq!((t.counters(s, "lore"), aimed(t)), (2, 2));
                assert_eq!(p1s(t, &[copter, b]), vec![1, 1]);
                assert!(kw(t, b, K::Vigilance) && !kw(t, copter, K::Vigilance));
                swing(t, P1, &[b]);
                assert!(!tapped(t, b), "vigilance");
                next_turn(t);
                assert!(!kw(t, b, K::Vigilance), "until end of turn");
                // Chapter III exiles it and returns it transformed: no counter.
                next_main(t, P0);
                assert_eq!(aimed(t), 2);
                let s = t.g.current(s);
                assert_eq!(t.obj_now(s).chars.name, "Seshiro's Living Legacy");
                assert_eq!(p1s(t, &[copter, b]), vec![1, 1]);
            },
        ),
        // "III — Return target creature card from your graveyard to the battlefield. Put a
        // +1/+1 counter on it. It gains haste until your next turn."
        ("Kardur's Vicious Return", |t, n| {
            cr!("715.2b", "715.4", "702.10b", "611.2a");
            ruling!(
                "Kardur's Vicious Return",
                "Once the number of lore counters on a Saga is greater than or equal to the greatest number among its chapter abilities, the Saga's controller sacrifices it"
            );
            let s = t.battlefield(P0, n);
            lore(t, s, 2);
            let (b, _, _) = board(t);
            let g = t.graveyard(P0, "Hill Giant");
            let mem = t.graveyard(P0, "Memnite");
            let ring = t.graveyard(P0, "Sol Ring");
            let theirs = t.graveyard(P1, "Hill Giant");
            t.answer_targets(P0, &[obj(g)]);
            next_main(t, P0);
            offers(t, &[obj(g), obj(mem)], &[obj(ring), obj(theirs), obj(b)]);
            assert_eq!(left_to(t, s), Some(Zone::Graveyard(P0)));
            assert_eq!((p1(t, g), t.pt(g)), (1, (4, 4)));
            assert!(kw(t, g, K::Haste));
            let g = t.g.current(g);
            swing(t, P1, &[g]);
            assert_eq!(t.life(P1), 16, "it attacks at once");
            at(t, P1, Step::End);
            assert!(kw(t, g, K::Haste), "through the opponent's turn");
            t.advance_to(P0, Step::Upkeep);
            assert!(!kw(t, g, K::Haste), "until your next turn");
            assert_eq!(p1(t, g), 1);
        }),
        // "IV — Put two +1/+1 counters on each other Moogle you control."
        ("Summon: Good King Mog XII", |t, n| {
            cr!("715.2b", "715.4");
            let s = t.battlefield(P0, n);
            lore(t, s, 3);
            let (b, _, _) = board(t);
            let m = t.battlefield(P0, "Delivery Moogle");
            let ch = t.battlefield(P0, "Woodland Changeling");
            let theirs = t.battlefield(P1, "Delivery Moogle");
            t.advance_to(P0, Step::PrecombatMain);
            next_turn(t);
            t.advance_to(P0, Step::PrecombatMain);
            t.settle();
            assert_eq!((t.stack_len(), t.counters(s, "lore")), (1, 4));
            t.resolve();
            assert_eq!(p1s(t, &[m, ch, b, theirs]), vec![2, 2, 0, 0]);
            assert_eq!(left_to(t, s), Some(Zone::Graveyard(P0)));
            assert_eq!(t.g.obj(s).counter("+1/+1"), 0, "each other Moogle");
        }),
        // "Visit — Put a +1/+1 counter on target creature you control. That creature gains
        // vigilance until end of turn."
        ("Foam Weapons Kiosk", |t, n| {
            cr!("702.159a", "701.52a", "702.20b", "115.1d");
            let k = t.battlefield(P0, n);
            let (b, theirs, ring) = board(t);
            let c2 = t.battlefield(P0, "Hill Giant");
            // Its lights are 2 and 6.
            for miss in [1, 3, 4, 5] {
                visit(t, miss);
            }
            assert_eq!((aimed(t), p1s(t, &[b, c2])), (0, vec![0, 0]));
            t.answer_targets(P0, &[obj(b)]);
            visit(t, 2);
            offers(t, &[obj(b), obj(c2)], &[obj(theirs), obj(ring), obj(k)]);
            t.answer_targets(P0, &[obj(b)]);
            visit(t, 6);
            assert_eq!(p1s(t, &[b, c2]), vec![2, 0]);
            assert!(kw(t, b, K::Vigilance) && !kw(t, c2, K::Vigilance));
            swing(t, P1, &[b]);
            assert!(!tapped(t, b), "vigilance");
            next_turn(t);
            assert!(!kw(t, b, K::Vigilance));
            assert_eq!(p1(t, b), 2);
        }),
        // "When the tenth +1/+1 counter is put on ~, you draw five cards and gain 5 life."
        ("Shang-Chi and the Ten Rings", |t, n| {
            cr!("122.7", "121.1", "119.3");
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            plus(t, b, 10);
            plus(t, c, 9);
            t.g.add_counters(obj(c), "charge", 3, None);
            t.resolve_all();
            assert_eq!((t.life(P0), t.hand_size(P0)), (20, 0), "nine");
            // "Whenever you draw a card, put a +1/+1 counter on Shang-Chi": the five cards
            // put five more on it, past the tenth.
            plus(t, c, 1);
            assert_eq!((lives(t), t.hand_size(P0)), (vec![25, 20], 5));
            assert_eq!(t.hand_size(P1), 0);
            assert_eq!(p1(t, c), 15);
            t.g.remove_counters(obj(c), "+1/+1", 7);
            // From eight to eleven at once.
            plus(t, c, 3);
            assert_eq!((t.life(P0), t.hand_size(P0)), (30, 10));
            assert_eq!(p1(t, c), 16);
            plus(t, c, 1);
            assert_eq!((t.life(P0), t.hand_size(P0)), (30, 10));
        }),
        // "When you cycle this card, put two +1/+1 counters on up to one target creature or
        // Vehicle. It gains trample and indestructible until end of turn."
        ("Agonasaur Rex", |t, n| {
            cr!("702.29c", "115.6", "702.12b", "611.2a");
            ruling!(
                "Agonasaur Rex",
                "These triggered abilities resolve before you draw from the cycling ability."
            );
            let (b, theirs, ring) = board(t);
            let copter = t.battlefield(P1, "Smuggler's Copter");
            t.answer_targets(P0, &[obj(copter)]);
            cycle(t, n, &["Forest", "Forest", "Forest"]);
            offers_n(t, (0, 1), &[obj(b), obj(theirs), obj(copter)], &[obj(ring)]);
            assert_eq!(t.stack_len(), 2);
            t.resolve();
            assert_eq!((p1(t, copter), t.hand_size(P0)), (2, 0));
            t.resolve();
            assert_eq!(t.hand_size(P0), 1, "the cycling ability");
            assert!(kw(t, copter, K::Trample) && kw(t, copter, K::Indestructible));
            assert!(!kw(t, b, K::Trample) && !kw(t, b, K::Indestructible));
            kill(t, copter);
            assert!(t.on_battlefield(copter), "indestructible");
            next_turn(t);
            assert!(!kw(t, copter, K::Trample) && !kw(t, copter, K::Indestructible));
            assert_eq!(p1(t, copter), 2);
            // No target; and discarding it isn't cycling it.
            jump(t, P0);
            t.answer_targets(P0, &[]);
            cycle(t, n, &["Forest", "Forest", "Forest"]);
            t.resolve_all();
            assert_eq!(p1s(t, &[b, theirs, copter]), vec![0, 0, 2]);
            assert_eq!(aimed(t), 2);
            discards_plainly(t, n);
            assert_eq!(aimed(t), 2);
        }),
        // "When you cycle this card, you may put four +1/+1 counters on target creature."
        ("Decree of Savagery", |t, n| {
            cr!("702.29c", "603.5", "608.2b");
            ruling!(
                "Decree of Savagery",
                "You can cycle this card even if there are no legal targets for the triggered ability."
            );
            ruling!(
                "Decree of Savagery",
                "The triggered ability will resolve before you draw a card from the cycling ability."
            );
            ruling!(
                "Decree of Savagery",
                "all of its targets have become illegal), the cycling ability will still resolve"
            );
            let six = ["Forest"; 6];
            cycle(t, n, &six);
            assert_eq!((t.stack_len(), aimed(t)), (1, 0), "no creature");
            t.resolve_all();
            assert_eq!(t.hand_size(P0), 1);
            let (b, theirs, ring) = board(t);
            t.answer_targets(P0, &[obj(theirs)]);
            cycle(t, n, &six);
            offers(t, &[obj(b), obj(theirs)], &[obj(ring)]);
            t.answer_yes(P0, true);
            t.resolve();
            assert_eq!(p1s(t, &[theirs, b]), vec![4, 0]);
            assert_eq!(t.hand_size(P0), 1);
            t.resolve();
            assert_eq!(t.hand_size(P0), 2);
            t.answer_targets(P0, &[obj(b)]);
            t.answer_yes(P0, false);
            cycle(t, n, &six);
            t.resolve_all();
            assert_eq!((p1(t, b), t.hand_size(P0)), (0, 3), "declined");
            assert_eq!(asked_yes(t, P0), 2);
            t.answer_targets(P0, &[obj(b)]);
            cycle(t, n, &six);
            moves(t, b, Zone::Exile);
            assert_eq!((t.stack_len(), t.hand_size(P0)), (0, 4));
            t.answer_targets(P0, &[obj(theirs)]);
            discards_plainly(t, n);
            assert_eq!((aimed(t), p1(t, theirs)), (3, 4));
        }),
        // "When you unlock this door, manifest dread, then put two +1/+1 counters and a
        // trample counter on that creature."
        ("Experimental Lab // Staff Room", |t, n| {
            cr!("709.5e", "709.5h", "701.62a", "122.1b");
            ruling!(
                "Experimental Lab // Staff Room",
                "If a Room enters from any zone other than the stack, it will enter with both halves locked."
            );
            let b = t.battlefield(P0, "Grizzly Bears");
            let r = etb(t, P0, n);
            assert_eq!(mtg_engine::rooms::unlocked(&t.g, r), [false, false]);
            let giant = t.library_top(P0, "Hill Giant");
            let ox = t.library_top(P0, "Pillarfield Ox");
            t.lands(P0, "Forest", 7);
            unlock(t, r, 1);
            assert_eq!(gy(t, P0), vec![], "the other door");
            t.answer_choose(P0, &[obj(giant)]);
            unlock(t, r, 0);
            let m = t.g.current(giant);
            assert!(t.on_battlefield(m) && t.obj_now(m).face_down);
            assert_eq!(t.zone(ox), Zone::Graveyard(P0));
            assert_eq!((p1(t, m), t.counters(m, "trample")), (2, 1));
            assert_eq!((t.pt(m), kw(t, m, K::Trample)), ((4, 4), true));
            assert_eq!(p1(t, b), 0);
            // Cast as its left half: that door unlocks as it enters.
            let mut t = TestGame::new(2);
            let giant = t.library_top(P0, "Hill Giant");
            t.library_top(P0, "Pillarfield Ox");
            t.lands(P0, "Forest", 4);
            let c = t.hand(P0, n);
            t.answer_choose(P0, &[obj(giant)]);
            t.cast(P0, c).method(CastMethod::Half(0)).go();
            t.resolve_all();
            let m = t.g.current(giant);
            assert_eq!((p1(&t, m), t.counters(m, "trample")), (2, 1));
        }),
    ]);
}

#[test]
fn counters_as_it_dies_leaves_or_enters() {
    cr!("122.1a");
    cases(&[
        // "When this creature dies, if it wasn't a Demon, return it to the battlefield under
        // its owner's control with two +1/+1 counters on it. It's a Demon in addition to its
        // other types."
        ("Infernal Vessel", |t, n| {
            cr!("603.4", "603.10a", "205.1b", "122.6");
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            assert_eq!(dies_to_stack(t, b), 0, "another creature");
            give(t, c, P1);
            t.g.turn.active = P0;
            kill(t, c);
            let c2 = t.g.current(c);
            assert!(c2 != c && plain(t, c2));
            assert_eq!(t.obj_now(c2).controller, P0, "its owner's control");
            assert_eq!((p1(t, c2), t.pt(c2)), (2, (4, 3)));
            for s in ["Demon", "Human", "Cleric"] {
                assert!(t.obj_now(c2).chars.has_subtype(s), "{s}");
            }
            assert_eq!(dies_to_stack(t, c2), 0, "it was a Demon");
            assert!(t.in_graveyard(P0, n));
            // Not dying.
            let c = t.battlefield(P0, n);
            moves(t, c, Zone::Exile);
            assert_eq!((t.zone(c), t.stack_len()), (Zone::Exile, 0));
        }),
        // "When Mikey & Mona enter, choose one or both. Each mode must target a different
        // player. • Target player chooses a creature they control and puts two +1/+1 counters
        // on it. • Target player returns a creature or land card from their graveyard to their
        // hand."
        ("Mikey & Mona, Mutant Sitters", |t, n| {
            cr!("700.2b", "700.2d", "115.1d", "608.2d");
            let (b, theirs, ring) = board(t);
            let their2 = t.battlefield(P1, "Hill Giant");
            let their_ring = t.battlefield(P1, "Sol Ring");
            let f = t.graveyard(P0, "Forest");
            let elf = t.graveyard(P0, "Llanowar Elves");
            let bolt = t.graveyard(P0, "Lightning Bolt");
            let their_card = t.graveyard(P1, "Forest");
            modes(t, &[0, 1]);
            t.answer_targets(P0, &[pl(P1)]);
            t.answer_targets(P0, &[pl(P0)]);
            t.answer_choose(P1, &[obj(their2)]);
            t.answer_choose(P0, &[obj(f)]);
            let c = etb(t, P0, n);
            assert_eq!(last_modes(t), (vec![0, 1], 1, 2));
            assert_eq!(bounds(t), vec![(1, 1); 2]);
            assert_eq!(p1s(t, &[their2, theirs, b, c]), vec![2, 0, 0, 0]);
            assert_eq!(
                (t.zone(f), t.zone(elf)),
                (Zone::Hand(P0), Zone::Graveyard(P0))
            );
            assert_eq!(t.zone(their_card), Zone::Graveyard(P1));
            let asked: Vec<Vec<Entity>> = t
                .asked()
                .into_iter()
                .filter_map(|(_, d)| match d {
                    Decision::ChooseEntities { candidates, .. } => Some(candidates),
                    _ => None,
                })
                .collect();
            assert_eq!(asked.len(), 2);
            among(
                t,
                &asked[0],
                &[obj(theirs), obj(their2)],
                &[obj(b), obj(c), obj(their_ring)],
            );
            among(
                t,
                &asked[1],
                &[obj(f), obj(elf)],
                &[obj(bolt), obj(ring), obj(their_card)],
            );
            // The same player for both modes isn't legal: the second mode's player differs.
            let k = target_choices(t, P0);
            assert!(!k[1].contains(&pl(P1)), "a different player");
            moves(t, c, Zone::Exile);
            modes(t, &[0]);
            t.answer_targets(P0, &[pl(P0)]);
            t.answer_choose(P0, &[obj(b)]);
            etb(t, P0, n);
            assert_eq!(p1(t, b), 2);
            assert_eq!(t.zone(elf), Zone::Graveyard(P0), "one mode");
            other_enters(t);
            // The second mode alone, with the opponent.
            let c = t.named_on_battlefield(n)[0];
            moves(t, c, Zone::Exile);
            modes(t, &[1]);
            t.answer_targets(P0, &[pl(P1)]);
            t.answer_choose(P1, &[obj(their_card)]);
            etb(t, P0, n);
            assert_eq!(t.zone(their_card), Zone::Hand(P1));
            assert_eq!(t.zone(elf), Zone::Graveyard(P0));
        }),
        // "When this creature leaves the battlefield, put its +1/+1 counters on target
        // creature you control."
        ("Selfless Police Captain", |t, n| {
            cr!("603.6c", "603.10a", "122.8", "115.1d");
            let (b, theirs, ring) = board(t);
            // "This creature enters with a +1/+1 counter on it."
            let c = etb(t, P0, n);
            assert_eq!(p1(t, c), 1);
            plus(t, c, 2);
            t.g.add_counters(obj(c), "charge", 1, None);
            let x = with_p1p1(t, P0, "Hill Giant", 1);
            moves(t, x, Zone::Exile);
            assert_eq!(aimed(t), 0, "another creature left");
            let g = t.battlefield(P0, "Hill Giant");
            t.answer_targets(P0, &[obj(b)]);
            moves(t, c, Zone::Hand(P0));
            offers(t, &[obj(b), obj(g)], &[obj(theirs), obj(ring)]);
            assert_eq!((p1(t, b), t.counters(b, "charge")), (3, 0));
            let c = etb(t, P0, n);
            t.answer_targets(P0, &[obj(b)]);
            kill(t, c);
            assert_eq!(p1(t, b), 4, "dying is leaving, too");
        }),
        // "When this creature enters or dies, put a +1/+1 counter on target creature or
        // Vehicle you control."
        ("Seven-Tail Mentor", |t, n| {
            cr!("603.6a", "603.6c", "115.1d");
            let (b, theirs, ring) = board(t);
            let copter = t.battlefield(P0, "Smuggler's Copter");
            let tv = t.battlefield(P1, "Smuggler's Copter");
            t.answer_targets(P0, &[obj(copter)]);
            let c = etb(t, P0, n);
            offers(
                t,
                &[obj(b), obj(copter), obj(c)],
                &[obj(theirs), obj(tv), obj(ring)],
            );
            assert_eq!(p1s(t, &[copter, b, c]), vec![1, 0, 0]);
            other_enters(t);
            let x = t.named_on_battlefield("Grizzly Bears");
            assert_eq!(dies_to_stack(t, x[x.len() - 1]), 0, "another creature");
            t.answer_targets(P0, &[obj(b)]);
            kill(t, c);
            offers(
                t,
                &[obj(b), obj(copter)],
                &[obj(theirs), obj(tv), obj(ring)],
            );
            assert_eq!(p1s(t, &[copter, b]), vec![1, 1]);
            let c = t.battlefield(P0, n);
            moves(t, c, Zone::Exile);
            assert_eq!(aimed(t), 2, "exiled, it didn't die");
        }),
        // "When this creature enters or dies, put a +1/+1 counter on target creature you
        // control."
        ("Reputable Merchant", |t, n| {
            cr!("603.6a", "603.6c", "115.1d");
            let (b, theirs, ring) = board(t);
            let copter = t.battlefield(P0, "Smuggler's Copter");
            let no = [obj(theirs), obj(ring), obj(copter)];
            t.answer_targets(P0, &[obj(b)]);
            let c = etb(t, P0, n);
            offers(t, &[obj(b), obj(c)], &no);
            assert_eq!(p1s(t, &[b, c]), vec![1, 0]);
            other_enters(t);
            let x = t.named_on_battlefield("Grizzly Bears");
            assert_eq!(dies_to_stack(t, x[x.len() - 1]), 0, "another creature");
            t.answer_targets(P0, &[obj(b)]);
            kill(t, c);
            offers(t, &[obj(b)], &no);
            assert_eq!(p1(t, b), 2);
            let c = t.battlefield(P0, n);
            moves(t, c, Zone::Hand(P0));
            assert_eq!(aimed(t), 2, "it didn't die");
        }),
        // "When this creature enters, choose one — • Put a +1/+1 counter on each of up to two
        // target creatures. • Return target creature card with mana value 2 or less from your
        // graveyard to your hand."
        ("Daily Bugle Reporters", |t, n| {
            cr!("700.2b", "115.6", "202.3e");
            ruling!(
                "Daily Bugle Reporters",
                "If a card in a graveyard has {X} in its mana cost, X is 0 when determining its mana value."
            );
            let (b, theirs, ring) = board(t);
            let walker = t.graveyard(P0, "Hangarback Walker");
            let bears = t.graveyard(P0, "Grizzly Bears");
            let courser = t.graveyard(P0, "Centaur Courser");
            let sol = t.graveyard(P0, "Sol Ring");
            let their_card = t.graveyard(P1, "Grizzly Bears");
            modes(t, &[0]);
            t.answer_targets(P0, &[obj(b), obj(theirs)]);
            let c = etb(t, P0, n);
            assert_eq!(last_modes(t), (vec![0, 1], 1, 1));
            offers_n(
                t,
                (0, 2),
                &[obj(b), obj(theirs), obj(c)],
                &[obj(ring), obj(bears)],
            );
            assert_eq!(p1s(t, &[b, theirs, c]), vec![1, 1, 0]);
            assert_eq!(t.hand_size(P0), 0);
            modes(t, &[1]);
            t.answer_targets(P0, &[obj(walker)]);
            etb(t, P0, n);
            offers(
                t,
                &[obj(walker), obj(bears)],
                &[obj(courser), obj(sol), obj(their_card), obj(b)],
            );
            assert_eq!(t.zone(walker), Zone::Hand(P0));
            assert_eq!(p1s(t, &[b, theirs, c]), vec![1, 1, 0]);
            modes(t, &[0]);
            t.answer_targets(P0, &[]);
            etb(t, P0, n);
            assert_eq!(aimed(t), 3);
            assert_eq!(p1s(t, &[b, theirs, c]), vec![1, 1, 0], "up to two");
        }),
        // "When White Widow enters, choose one — • Put a +1/+1 counter on each of up to two
        // target creatures. • Return target artifact or enchantment card from your graveyard
        // to your hand."
        ("White Widow, Free Agent", |t, n| {
            cr!("700.2b", "115.6");
            let (b, theirs, ring) = board(t);
            let sol = t.graveyard(P0, "Sol Ring");
            let anthem = t.graveyard(P0, "Glorious Anthem");
            let bears = t.graveyard(P0, "Grizzly Bears");
            let their_card = t.graveyard(P1, "Sol Ring");
            modes(t, &[0]);
            t.answer_targets(P0, &[obj(b), obj(theirs)]);
            let c = etb(t, P0, n);
            assert_eq!(last_modes(t), (vec![0, 1], 1, 1));
            offers_n(
                t,
                (0, 2),
                &[obj(b), obj(theirs), obj(c)],
                &[obj(ring), obj(bears)],
            );
            assert_eq!(p1s(t, &[b, theirs, c]), vec![1, 1, 0]);
            assert_eq!(t.hand_size(P0), 0);
            moves(t, c, Zone::Exile);
            modes(t, &[1]);
            t.answer_targets(P0, &[obj(anthem)]);
            let c = etb(t, P0, n);
            offers(
                t,
                &[obj(sol), obj(anthem)],
                &[obj(bears), obj(their_card), obj(ring)],
            );
            assert_eq!(t.zone(anthem), Zone::Hand(P0));
            assert_eq!(p1s(t, &[b, theirs, c]), vec![1, 1, 0]);
            moves(t, c, Zone::Exile);
            modes(t, &[0]);
            t.answer_targets(P0, &[obj(theirs)]);
            etb(t, P0, n);
            assert_eq!(p1s(t, &[b, theirs]), vec![1, 2], "one of up to two");
            other_enters(t);
        }),
        // "When this creature enters, choose one — • Put a +1/+1 counter on target creature
        // you control. • This creature fights target creature token. • Destroy target artifact
        // or enchantment."
        ("Hivespine Wolverine", |t, n| {
            cr!("700.2b", "701.14a", "701.8a");
            let (b, theirs, ring) = board(t);
            let soldiers = makes_tokens(t, P1, "Raise the Alarm");
            let mine = makes_tokens(t, P0, "Raise the Alarm");
            let anthem = t.battlefield(P1, "Ghostly Prison");
            // "When this creature enters, investigate."
            etb(t, P1, "Thraben Inspector");
            let clue = *all_tokens(t, P1).last().expect("a Clue");
            assert!(t.obj_now(clue).chars.has_subtype("Clue"));
            modes(t, &[0]);
            t.answer_targets(P0, &[obj(b)]);
            let c = etb(t, P0, n);
            assert_eq!(last_modes(t), (vec![0, 1, 2], 1, 1));
            offers(
                t,
                &[obj(b), obj(c), obj(mine[0])],
                &[obj(theirs), obj(ring)],
            );
            assert_eq!(p1s(t, &[b, c]), vec![1, 0]);
            modes(t, &[1]);
            t.answer_targets(P0, &[obj(soldiers[0])]);
            let c = etb(t, P0, n);
            offers(
                t,
                &[obj(soldiers[0]), obj(soldiers[1]), obj(mine[0])],
                &[obj(theirs), obj(b), obj(c), obj(clue)],
            );
            assert_eq!(left_to(t, soldiers[0]), Some(Zone::Graveyard(P1)));
            assert!(t.on_battlefield(soldiers[1]));
            assert_eq!(damage(t, c), 1, "they fought");
            modes(t, &[2]);
            t.answer_targets(P0, &[obj(anthem)]);
            let c = etb(t, P0, n);
            offers(t, &[obj(anthem), obj(ring)], &[obj(theirs), obj(c)]);
            assert!(!t.on_battlefield(anthem) && t.on_battlefield(ring));
            assert_eq!(p1s(t, &[b, c]), vec![1, 0]);
        }),
        // "When this creature enters, choose one — • Return target legendary card from your
        // graveyard to your hand. • Put a +1/+1 counter on target creature. It gains vigilance
        // and indestructible until end of turn."
        ("Fateshaper Aspirant", |t, n| {
            cr!("700.2b", "702.12b", "702.20b");
            let (b, theirs, ring) = board(t);
            let karakas = t.graveyard(P0, "Karakas");
            let dog = t.graveyard(P0, "Isamaru, Hound of Konda");
            let bears = t.graveyard(P0, "Grizzly Bears");
            let their_card = t.graveyard(P1, "Karakas");
            modes(t, &[0]);
            t.answer_targets(P0, &[obj(karakas)]);
            etb(t, P0, n);
            assert_eq!(last_modes(t), (vec![0, 1], 1, 1));
            offers(
                t,
                &[obj(karakas), obj(dog)],
                &[obj(bears), obj(their_card), obj(b)],
            );
            assert_eq!(t.zone(karakas), Zone::Hand(P0));
            modes(t, &[1]);
            t.answer_targets(P0, &[obj(b)]);
            let c = etb(t, P0, n);
            offers(t, &[obj(b), obj(theirs), obj(c)], &[obj(ring), obj(dog)]);
            assert_eq!(p1s(t, &[b, theirs, c]), vec![1, 0, 0]);
            assert!(kw(t, b, K::Vigilance) && kw(t, b, K::Indestructible));
            assert!(!kw(t, c, K::Vigilance) && !kw(t, c, K::Indestructible));
            kill(t, b);
            assert!(t.on_battlefield(b));
            swing(t, P1, &[b]);
            assert!(!tapped(t, b));
            next_turn(t);
            assert!(!kw(t, b, K::Vigilance) && !kw(t, b, K::Indestructible));
            assert_eq!(p1(t, b), 1);
        }),
    ]);
}

#[test]
fn counters_distributed_or_dependent_as_it_enters() {
    cr!("603.6a", "122.1a");
    cases(&[
        // "When Rhino enters, destroy target artifact or land. Distribute three +1/+1 counters
        // among up to three other target creatures. They gain trample until end of turn."
        ("Rhino, Terrible Trampler", |t, n| {
            cr!("601.2d", "115.6", "603.3d", "611.2a");
            interp!("other-target-than-the-last-of-its-kind");
            let (b, theirs, ring) = board(t);
            let g = t.battlefield(P0, "Hill Giant");
            t.battlefield(P1, "Hill Giant");
            let anthem = t.battlefield(P1, "Ghostly Prison");
            let land = t.battlefield(P1, "Wastes");
            t.answer_targets(P0, &[obj(land)]);
            t.answer_targets(P0, &[obj(b), obj(theirs)]);
            divide(t, &[2, 1]);
            let c = etb(t, P0, n);
            let k = target_choices(t, P0);
            assert_eq!(k.len(), 2);
            among(t, &k[0], &[obj(land), obj(ring)], &[obj(anthem), obj(b)]);
            // Creatures other than Rhino, the last creature mentioned.
            among(
                t,
                &k[1],
                &[obj(b), obj(theirs), obj(g)],
                &[obj(ring), obj(c)],
            );
            assert_eq!(bounds(t), vec![(1, 1), (0, 3)], "of four");
            assert!(!t.on_battlefield(land) && t.on_battlefield(ring));
            assert_eq!(p1s(t, &[b, theirs, g, c]), vec![2, 1, 0, 0]);
            assert!(kw(t, b, K::Trample) && kw(t, theirs, K::Trample));
            assert!(!kw(t, g, K::Trample));
            next_turn(t);
            assert!(!kw(t, b, K::Trample) && !kw(t, theirs, K::Trample));
            moves(t, c, Zone::Exile);
            t.answer_targets(P0, &[obj(ring)]);
            t.answer_targets(P0, &[]);
            etb(t, P0, n);
            assert!(!t.on_battlefield(ring));
            assert_eq!(p1s(t, &[b, theirs, g]), vec![2, 1, 0], "no creature");
            // (With a target for the ability.)
            t.battlefield(P1, "Wastes");
            other_enters(t);
        }),
        // "When this creature enters, destroy up to one target artifact or enchantment with
        // mana value X or less. If X is 5 or more, you draw a card. If X is 10 or more, double
        // the number of +1/+1 counters on any number of other target creatures."
        ("Kinetic Ooze", |t, n| {
            cr!("107.3m", "115.6", "701.10e", "202.3e");
            ruling!(
                "Kinetic Ooze",
                "If a permanent has {X} in its mana cost, X is 0 for the purpose of determining its mana value."
            );
            interp!("other-target-than-the-last-of-its-kind");
            let (b, theirs, ring) = board(t);
            let lotus = t.battlefield(P1, "Gilded Lotus");
            let anthem = t.battlefield(P1, "Ghostly Prison");
            let chalice = t.battlefield(P1, "Chalice of the Void");
            plus(t, b, 1);
            plus(t, theirs, 3);
            t.g.add_counters(obj(theirs), "charge", 1, None);
            // X is 4.
            t.answer_targets(P0, &[obj(chalice)]);
            t.answer_targets(P0, &[obj(b)]);
            let c = cast_x(t, n, 4);
            let k = target_choices(t, P0);
            among(
                t,
                &k[0],
                &[obj(ring), obj(anthem), obj(chalice)],
                &[obj(lotus), obj(b)],
            );
            assert_eq!(bounds(t)[0], (0, 1));
            assert!(!t.on_battlefield(chalice) && t.on_battlefield(anthem));
            assert_eq!((p1(t, c), t.hand_size(P0)), (4, 0));
            assert_eq!(p1s(t, &[b, theirs]), vec![1, 3]);
            t.clear_answers();
            // X is 5.
            t.answer_targets(P0, &[obj(lotus)]);
            t.answer_targets(P0, &[obj(b)]);
            let c5 = cast_x(t, n, 5);
            assert!(!t.on_battlefield(lotus) && t.on_battlefield(anthem));
            assert_eq!((p1(t, c5), t.hand_size(P0)), (5, 1));
            assert_eq!(t.hand_size(P1), 0, "you draw");
            assert_eq!(p1s(t, &[b, theirs, c]), vec![1, 3, 4]);
            t.clear_answers();
            // X is 9: nothing is doubled.
            t.answer_targets(P0, &[]);
            t.answer_targets(P0, &[obj(b)]);
            let c9 = cast_x(t, n, 9);
            assert_eq!((p1(t, c9), t.hand_size(P0)), (9, 2));
            assert_eq!(p1s(t, &[b, theirs, c, c5]), vec![1, 3, 4, 5]);
            t.clear_answers();
            // X is 10: no artifact or enchantment, and two creatures other than the new Ooze,
            // the last creature mentioned.
            t.answer_targets(P0, &[]);
            t.answer_targets(P0, &[obj(theirs), obj(c)]);
            let c10 = cast_x(t, n, 10);
            offers_n(
                t,
                (0, 5),
                &[obj(b), obj(theirs), obj(c), obj(c5)],
                &[obj(ring), obj(c10)],
            );
            assert!(t.on_battlefield(anthem) && t.on_battlefield(ring));
            assert_eq!((p1(t, c10), t.hand_size(P0)), (10, 3));
            assert_eq!(p1s(t, &[b, theirs, c, c5]), vec![1, 6, 8, 5]);
            assert_eq!(t.counters(theirs, "charge"), 1);
            t.clear_answers();
            // X is 12.
            t.answer_targets(P0, &[]);
            t.answer_targets(P0, &[obj(b)]);
            cast_x(t, n, 12);
            assert_eq!(p1s(t, &[b, theirs]), vec![2, 6]);
        }),
        // "When this creature enters, distribute three +1/+1 counters among one, two, or three
        // target creatures."
        ("Wurmskin Forger", |t, n| {
            cr!("601.2d", "603.3d");
            let (b, theirs, ring) = board(t);
            t.battlefield(P1, "Hill Giant");
            t.answer_targets(P0, &[obj(b), obj(theirs)]);
            divide(t, &[1, 2]);
            let c = etb(t, P0, n);
            offers_n(t, (1, 3), &[obj(b), obj(theirs), obj(c)], &[obj(ring)]);
            assert_eq!(p1s(t, &[b, theirs, c]), vec![1, 2, 0]);
            t.answer_targets(P0, &[obj(b)]);
            etb(t, P0, n);
            assert_eq!(p1s(t, &[b, theirs, c]), vec![4, 2, 0], "one target");
            t.answer_targets(P0, &[obj(b), obj(theirs), obj(c)]);
            etb(t, P0, n);
            assert_eq!(p1s(t, &[b, theirs, c]), vec![5, 3, 1], "three targets");
        }),
        // "When this Vehicle enters, distribute two +1/+1 counters among one or two other
        // target Vehicles and/or creatures you control."
        ("Cloudspire Skycycle", |t, n| {
            cr!("601.2d", "603.3d", "115.1d");
            let (b, theirs, ring) = board(t);
            t.battlefield(P0, "Hill Giant");
            let copter = t.battlefield(P0, "Smuggler's Copter");
            let tv = t.battlefield(P1, "Smuggler's Copter");
            t.answer_targets(P0, &[obj(b), obj(copter)]);
            let c = etb(t, P0, n);
            offers_n(
                t,
                (1, 2),
                &[obj(b), obj(copter)],
                &[obj(c), obj(theirs), obj(tv), obj(ring)],
            );
            assert_eq!(p1s(t, &[b, copter, c]), vec![1, 1, 0]);
            t.answer_targets(P0, &[obj(copter)]);
            etb(t, P0, n);
            assert_eq!(p1s(t, &[b, copter, c]), vec![1, 3, 0], "one target");
        }),
        // "When this creature enters, if it was kicked, put a +1/+1 counter on target creature
        // you control."
        ("Juniper Order Rootweaver", |t, n| {
            cr!("603.4", "702.33a", "702.33d");
            ruling!(
                "Juniper Order Rootweaver",
                "If you put a permanent with a kicker ability onto the battlefield without casting it, you can't kick it."
            );
            let (b, theirs, ring) = board(t);
            etb(t, P0, n);
            cast_resolve(t, P0, n, &[]);
            assert_eq!(aimed(t), 0, "not kicked");
            t.lands(P0, "Plains", 2);
            let g = t.battlefield(P0, "Forest");
            let c = t.hand(P0, n);
            t.answer_targets(P0, &[obj(b)]);
            t.cast(P0, c).kicked(true).go();
            t.resolve_all();
            assert!(tapped(t, g), "the kicker cost");
            let c = t.g.current(c);
            offers(t, &[obj(b), obj(c)], &[obj(theirs), obj(ring)]);
            assert_eq!(p1s(t, &[b, c]), vec![1, 0]);
            // Another kicked creature (kicker {4}).
            t.lands(P0, "Island", 7);
            let d = t.hand(P0, "Academy Drake");
            t.cast(P0, d).kicked(true).go();
            t.resolve_all();
            assert_eq!((p1(t, d), aimed(t)), (2, 1), "this creature");
        }),
        // "When Zegana enters, if you control another creature with a +1/+1 counter on it,
        // draw a card."
        ("Zegana, Utopian Speaker", |t, n| {
            cr!("603.4", "121.1");
            let (b, theirs, ring) = board(t);
            plus(t, theirs, 1);
            plus(t, ring, 1);
            t.g.add_counters(obj(b), "charge", 1, None);
            let enter = |t: &mut TestGame| {
                let id = t.enter(P0, n);
                t.settle();
                (id, t.stack_len())
            };
            let (c, s) = enter(t);
            assert_eq!(s, 0, "another creature you control, with a +1/+1 counter");
            moves(t, c, Zone::Exile);
            plus(t, b, 1);
            let (c, s) = enter(t);
            assert_eq!(s, 1);
            t.resolve_all();
            assert_eq!((t.hand_size(P0), t.hand_size(P1)), (1, 0));
            other_enters(t);
            moves(t, c, Zone::Exile);
            let (_, s) = enter(t);
            assert_eq!(s, 1);
            t.g.remove_counters(obj(b), "+1/+1", 1);
            t.resolve_all();
            assert_eq!(t.hand_size(P0), 1, "checked again as it resolves");
            // Its own counters don't count: Master Biomancer has it enter with some.
            t.battlefield(P0, "Master Biomancer");
            for z in t.named_on_battlefield(n) {
                moves(t, z, Zone::Exile);
            }
            let (z, s) = enter(t);
            assert_eq!((p1(t, z), s), (2, 0), "another creature");
        }),
        // "When this creature enters, mill three cards. You may put a land card from among the
        // cards milled this way into your hand. If you don't, put a +1/+1 counter on this
        // creature."
        ("Blanchwood Prowler", |t, n| {
            cr!("701.17a", "701.17c", "608.2c");
            let old = t.graveyard(P0, "Forest");
            let fill = |t: &mut TestGame| {
                (
                    t.library_top(P0, "Wastes"),
                    t.library_top(P0, "Grizzly Bears"),
                    t.library_top(P0, "Forest"),
                )
            };
            let (w, b, f) = fill(t);
            t.answer_choose_moved(P0, &[obj(w)]);
            let (cards, theirs) = (t.library_size(P0), t.library_size(P1));
            let c = etb(t, P0, n);
            assert_eq!(t.library_size(P0), cards - 3);
            assert_eq!(t.library_size(P1), theirs);
            assert_eq!(choice_bounds(t), (0, 1), "you may, a land card");
            let offered = last_offered(t);
            assert!(!offered.contains(&obj(old)), "milled this way");
            let mut names: Vec<_> = offered
                .iter()
                .map(|e| t.g.obj(e.object().expect("a card")).chars.name.to_string())
                .collect();
            names.sort();
            assert_eq!(names, ["Forest", "Wastes"], "the land cards");
            assert_eq!(t.zone(w), Zone::Hand(P0));
            assert_eq!(
                (t.zone(b), t.zone(f)),
                (Zone::Graveyard(P0), Zone::Graveyard(P0))
            );
            assert_eq!(p1(t, c), 0);
            // A land card is there, and declined.
            let (w, ..) = fill(t);
            t.answer_choose(P0, &[]);
            let c = etb(t, P0, n);
            assert_eq!(choices(t), 2);
            assert_eq!((t.zone(w), p1(t, c)), (Zone::Graveyard(P0), 1));
            // No land card (two in the graveyard already weren't milled this way).
            for _ in 0..3 {
                t.library_top(P0, "Grizzly Bears");
            }
            let c = etb(t, P0, n);
            assert_eq!((p1(t, c), t.hand_size(P0)), (1, 1));
            other_enters(t);
        }),
        // "When Foggy Nelson enters, put a +1/+1 counter on another target creature you
        // control. It gains hexproof until end of turn."
        ("Foggy Nelson, On Retainer", |t, n| {
            cr!("115.1d", "702.11b");
            let (b, theirs, ring) = board(t);
            let g = t.battlefield(P0, "Hill Giant");
            t.answer_targets(P0, &[obj(b)]);
            let c = etb(t, P0, n);
            offers(t, &[obj(b), obj(g)], &[obj(c), obj(theirs), obj(ring)]);
            assert_eq!(p1s(t, &[b, g, c]), vec![1, 0, 0]);
            assert!(!boltable_by_p1(t, b) && boltable_by_p1(t, g));
            next_turn(t);
            assert!(boltable_by_p1(t, b), "until end of turn");
            assert_eq!(p1(t, b), 1);
            other_enters(t);
        }),
        // "When this creature enters, put a +1/+1 counter on each of up to two target creatures
        // you control."
        ("Earth Kingdom Soldier", |t, n| {
            cr!("115.1d", "115.6");
            let (b, theirs, ring) = board(t);
            let g = t.battlefield(P0, "Hill Giant");
            t.answer_targets(P0, &[obj(b), obj(g)]);
            let c = etb(t, P0, n);
            offers_n(
                t,
                (0, 2),
                &[obj(b), obj(g), obj(c)],
                &[obj(theirs), obj(ring)],
            );
            assert_eq!(p1s(t, &[b, g, c]), vec![1, 1, 0]);
            t.answer_targets(P0, &[obj(b)]);
            etb(t, P0, n);
            assert_eq!(p1s(t, &[b, g, c]), vec![2, 1, 0]);
            t.answer_targets(P0, &[]);
            etb(t, P0, n);
            assert_eq!((aimed(t), p1s(t, &[b, g, c])), (3, vec![2, 1, 0]));
        }),
        // "When this creature enters, put a +1/+1 counter on target creature you control
        // without flying."
        ("Pileated Provisioner", |t, n| {
            cr!("115.1d");
            let (b, theirs, ring) = board(t);
            let g = t.battlefield(P0, "Hill Giant");
            let flier = t.battlefield(P0, "Air Elemental");
            t.answer_targets(P0, &[obj(b)]);
            let c = etb(t, P0, n);
            offers(
                t,
                &[obj(b), obj(g)],
                &[obj(c), obj(flier), obj(theirs), obj(ring)],
            );
            assert_eq!(p1s(t, &[b, g, c, flier]), vec![1, 0, 0, 0]);
            other_enters(t);
        }),
        // "When Rakdos Joins Up enters, return target creature card from your graveyard to the
        // battlefield with two additional +1/+1 counters on it."
        ("Rakdos Joins Up", |t, n| {
            cr!("122.6", "115.1d");
            // "This creature enters with three +1/+1 counters on it."
            let goo = t.graveyard(P0, "Chaotic Goo");
            let dog = t.graveyard(P0, "Isamaru, Hound of Konda");
            let ring = t.graveyard(P0, "Sol Ring");
            let theirs = t.graveyard(P1, "Grizzly Bears");
            t.answer_targets(P0, &[obj(goo)]);
            let r = etb(t, P0, n);
            offers(t, &[obj(goo), obj(dog)], &[obj(ring), obj(theirs)]);
            assert_eq!((p1(t, goo), t.pt(goo)), (5, (5, 5)));
            assert!(plain(t, goo) && t.obj_now(goo).controller == P0);
            moves(t, r, Zone::Exile);
            t.answer_targets(P0, &[obj(dog)]);
            etb(t, P0, n);
            assert_eq!((p1(t, dog), t.pt(dog)), (2, (4, 4)));
            // "Whenever a legendary creature you control dies, ~ deals damage equal to that
            // creature's power to target opponent."
            ruling!(
                "Rakdos Joins Up",
                "Use the power of the legendary creature as it last existed on the battlefield"
            );
            kill(t, goo);
            assert_eq!(lives(t), vec![20, 20], "not legendary");
            t.answer_targets(P0, &[pl(P1)]);
            kill(t, dog);
            assert_eq!(lives(t), vec![20, 16]);
        }),
        // "When Rescue enters, return up to one other target artifact or creature you control
        // to its owner's hand. If it was an artifact, put a +1/+1 counter on Rescue."
        ("Rescue, Pepper Potts", |t, n| {
            cr!("115.6", "608.2h");
            let (b, theirs, ring) = board(t);
            let their_ring = t.battlefield(P1, "Sol Ring");
            let anthem = t.battlefield(P0, "Glorious Anthem");
            give(t, ring, P1);
            give(t, their_ring, P0);
            t.answer_targets(P0, &[obj(their_ring)]);
            let c = etb(t, P0, n);
            offers_n(
                t,
                (0, 1),
                &[obj(b), obj(their_ring)],
                &[obj(c), obj(theirs), obj(ring), obj(anthem)],
            );
            assert_eq!(t.zone(their_ring), Zone::Hand(P1), "its owner's hand");
            assert_eq!(p1(t, c), 1);
            moves(t, c, Zone::Exile);
            t.answer_targets(P0, &[obj(b)]);
            let c = etb(t, P0, n);
            assert_eq!((t.zone(b), p1(t, c)), (Zone::Hand(P0), 0));
            moves(t, c, Zone::Exile);
            t.battlefield(P0, "Sol Ring");
            t.answer_targets(P0, &[]);
            let c = etb(t, P0, n);
            assert_eq!((aimed(t), p1(t, c)), (3, 0), "up to one");
            other_enters(t);
        }),
        // "When Teyo enters, target permanent you control gains deathtouch until end of turn.
        // Put a +1/+1 counter on it if it's a creature. Put a loyalty counter on it if it's a
        // planeswalker."
        ("Teyo, Diamondblade Mage", |t, n| {
            cr!("115.1d", "702.2b", "306.5b");
            teyo(t, n, K::Deathtouch);
        }),
        // "When Teyo enters, target permanent you control gains hexproof until end of turn. Put
        // a +1/+1 counter on it if it's a creature. Put a loyalty counter on it if it's a
        // planeswalker."
        ("Teyo, Lightshield Expert", |t, n| {
            cr!("115.1d", "702.11b", "306.5b");
            teyo(t, n, K::Hexproof);
        }),
        // "When Maga enters, target player loses life equal to the number of +1/+1 counters on
        // it."
        ("Maga, Traitor to Mortals", |t, n| {
            cr!("119.3", "608.2h", "107.3m");
            t.battlefield(P0, "Glorious Anthem");
            t.answer_targets(P0, &[pl(P1)]);
            let c = cast_x(t, n, 4);
            offers(t, &[pl(P0), pl(P1)], &[obj(c)]);
            assert_eq!((p1(t, c), t.pt(c)), (4, (5, 5)));
            assert_eq!(lives(t), vec![20, 16], "its counters, not its power");
            other_enters(t);
            moves(t, c, Zone::Exile);
            // It has gained a counter and died by the time the ability resolves.
            t.answer_targets(P0, &[pl(P0)]);
            let c = pay(t, P0, n);
            t.lands(P0, "Wastes", 2);
            t.cast(P0, c).x(2).go();
            t.resolve();
            t.settle();
            let c = t.g.current(c);
            assert_eq!(t.stack_len(), 1);
            t.g.add_counters(obj(c), "+1/+1", 1, None);
            kill(t, c);
            assert_eq!(lives(t), vec![17, 16]);
        }),
        // "When this creature enters, untap another target creature you control. If that
        // creature is a Bear, put a +1/+1 counter on it."
        ("Little Bear", |t, n| {
            cr!("115.1d", "701.26b", "608.2c");
            let (b, theirs, ring) = board(t);
            let g = t.battlefield(P0, "Hill Giant");
            for x in [b, g, theirs] {
                tap(t, x);
            }
            t.answer_targets(P0, &[obj(g)]);
            let c = etb(t, P0, n);
            offers(t, &[obj(b), obj(g)], &[obj(c), obj(theirs), obj(ring)]);
            assert!(!tapped(t, g) && tapped(t, b));
            assert_eq!(p1s(t, &[g, b, c]), vec![0, 0, 0], "a Giant");
            for _ in 0..2 {
                // Tapped, then already untapped.
                t.answer_targets(P0, &[obj(b)]);
                etb(t, P0, n);
                assert!(!tapped(t, b));
            }
            assert_eq!(p1s(t, &[g, b, c]), vec![0, 2, 0], "a Bear");
        }),
        // "When this creature is turned face up, put a +1/+1 counter on another target creature
        // you control."
        ("Guardian Shield-Bearer", |t, n| {
            cr!("708.8", "702.37b", "702.37e", "115.1d");
            let (b, theirs, ring) = board(t);
            etb(t, P0, n);
            assert_eq!(aimed(t), 0, "entering isn't turning face up");
            t.answer_targets(P0, &[obj(b)]);
            let up = ["Forest", "Wastes", "Wastes", "Wastes"];
            let c = face_down_then_up(t, n, K::Morph, &up);
            offers(t, &[obj(b)], &[obj(c), obj(theirs), obj(ring)]);
            assert_eq!(p1(t, b), 1);
            ruling!(
                "Guardian Shield-Bearer",
                "Turning a face-down creature with megamorph face up and putting a +1/+1 counter on it is a special action."
            );
            assert_eq!((p1(t, c), t.pt(c)), (1, (3, 2)), "megamorph");
        }),
        // "When this creature is turned face up, put a +1/+1 counter on each creature you
        // control. Creatures you control gain trample until end of turn."
        ("Greenbelt Radical", |t, n| {
            cr!("708.8", "702.168d", "611.2a", "611.2c");
            ruling!(
                "Greenbelt Radical",
                "Because the permanent is on the battlefield both before and after it's turned face up, turning a permanent face up doesn't cause any enters-the-battlefield abilities to trigger."
            );
            let (b, theirs, ring) = board(t);
            let first = etb(t, P0, n);
            assert_eq!(p1s(t, &[b, first]), vec![0, 0], "entering");
            let up = [
                "Forest", "Forest", "Wastes", "Wastes", "Wastes", "Wastes", "Wastes",
            ];
            // Soul Warden: "Whenever another creature enters, you gain 1 life." (Another
            // creature enters face down and is turned face up after this one.)
            t.battlefield(P0, "Soul Warden");
            let c = face_down_then_up(t, n, K::Disguise, &up);
            assert_eq!(t.life(P0), 22, "each entering, not turned face up");
            assert_eq!(p1s(t, &[c, first, b]), vec![1, 1, 1]);
            assert_eq!(p1s(t, &[theirs, ring]), vec![0, 0]);
            assert!(kw(t, c, K::Trample) && kw(t, b, K::Trample));
            assert!(!kw(t, theirs, K::Trample) && !kw(t, ring, K::Trample));
            let late = t.battlefield(P0, "Hill Giant");
            assert!(!kw(t, late, K::Trample), "it wasn't there");
            next_turn(t);
            assert!(!kw(t, c, K::Trample) && !kw(t, b, K::Trample));
            assert_eq!(p1s(t, &[c, first, b]), vec![1, 1, 1]);
        }),
    ]);
}

/// The Teyos' triggers, granting `k`: on a creature, a planeswalker, a permanent that is
/// neither, and one that is both.
fn teyo(t: &mut TestGame, n: &str, k: K) {
    let (b, theirs, ring) = board(t);
    let jace = t.battlefield(P0, "Jace Beleren");
    // "During your turn, Gideon Blackblade is a 4/4 Human Soldier creature with
    // indestructible that's still a planeswalker."
    let gideon = t.battlefield(P0, "Gideon Blackblade");
    let their_ring = t.battlefield(P1, "Sol Ring");
    let all = [b, ring, jace, gideon];
    for (i, target) in all.into_iter().enumerate() {
        t.answer_targets(P0, &[obj(target)]);
        let c = etb(t, P0, n);
        offers(
            t,
            &[obj(b), obj(ring), obj(jace), obj(gideon), obj(c)],
            &[obj(theirs), obj(their_ring)],
        );
        for (j, x) in all.into_iter().enumerate() {
            assert_eq!(kw(t, x, k), j <= i, "{k:?} on {}", t.obj_now(x).chars.name);
        }
        moves(t, c, Zone::Exile);
    }
    let c = t.battlefield(P0, n);
    other_enters(t);
    moves(t, c, Zone::Exile);
    assert_eq!(p1s(t, &all), vec![1, 0, 0, 1]);
    let loyalty: Vec<u32> = all.iter().map(|x| t.counters(*x, "loyalty")).collect();
    assert_eq!(loyalty, vec![0, 0, 4, 5]);
    if k == K::Hexproof {
        assert!(!boltable_by_p1(t, b));
    } else {
        let wall = t.battlefield(P1, "Wall of Stone");
        hits(t, ring, obj(wall), 1);
        assert!(!t.on_battlefield(wall), "deathtouch, from an artifact too");
    }
    next_turn(t);
    assert!(all.iter().all(|x| !kw(t, *x, k)), "until end of turn");
}
