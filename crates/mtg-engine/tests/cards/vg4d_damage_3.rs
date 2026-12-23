//! Structure-coverage tests (item `verified-gap-4`): abilities that trigger on damage (a
//! creature dealing combat damage, a source dealing noncombat damage, a permanent being
//! dealt damage), and abilities that deal damage when a creature attacks or becomes tapped;
//! each alone keeping a round-trip card from being verified. Each case checks the exact
//! result, and a near miss for each qualifier of the trigger: whose creature it is, its
//! characteristics, combat or noncombat damage, and a creature or a player as recipient.

use super::vg4d_common::*;

/// P1's `attackers` attack P0 in P1's next turn, unblocked.
fn p1_swings(t: &mut TestGame, attackers: &[ObjectId]) {
    next_main(t, P1);
    swing(t, P0, attackers);
}

#[test]
fn draws_when_a_creature_you_control_deals_combat_damage_to_a_player() {
    cr!("510.2", "510.3a", "603.2", "603.2c", "121.1");
    cases(&[
        // "Whenever a creature token you control deals combat damage to a player, draw a
        // card."
        ("Curiosity Crafter", |t, n| {
            let c = t.battlefield(P0, n);
            let mine = makes_tokens(t, P0, "Raise the Alarm");
            let theirs = makes_tokens(t, P1, "Raise the Alarm");
            let w = t.battlefield(P1, "Craw Wurm");
            next_main(t, P0);
            let (h, h1) = (t.hand_size(P0), t.hand_size(P1));
            swing(t, P1, &[c, mine[0], mine[1]]);
            assert_eq!(t.life(P1), 15);
            assert_eq!(t.hand_size(P0), h + 2, "two tokens, one other creature");
            assert_eq!(t.hand_size(P1), h1, "you draw");
            p1_swings(t, &theirs);
            assert_eq!((t.life(P0), t.hand_size(P0)), (18, h + 2), "theirs");
            // Noncombat damage; combat damage to a creature.
            next_main(t, P0);
            let h = t.hand_size(P0);
            hits(t, mine[0], pl(P1), 1);
            combat(t, &[(mine[0], pl(P1))], &[(w, mine[0])]);
            assert_eq!((t.life(P1), t.hand_size(P0)), (14, h));
            combat_hits_you(t, mine[1], 1);
            assert_eq!(t.hand_size(P0), h + 1, "a player: you too");
        }),
        // "Whenever an enchanted creature you control deals combat damage to a player, draw a
        // card."
        ("Ellivere of the Wild Court", |t, n| {
            t.battlefield(P0, n);
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Hill Giant");
            let plain = t.battlefield(P0, "Elite Vanguard");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let w = t.battlefield(P1, "Craw Wurm");
            let e = t.battlefield(P0, "Holy Strength");
            attach(t, e, a);
            // An opponent's Aura enchants it all the same; an Equipment doesn't.
            let e = t.battlefield(P1, "Holy Strength");
            attach(t, e, b);
            let e = t.battlefield(P0, "Bonesplitter");
            attach(t, e, plain);
            let e = t.battlefield(P0, "Holy Strength");
            attach(t, e, theirs);
            hits(t, a, pl(P1), 1);
            assert_eq!(t.hand_size(P0), 0, "noncombat damage");
            swing(t, P1, &[a, b, plain]);
            assert_eq!(t.life(P1), 19 - 11, "3 + 4 + 4");
            assert_eq!(t.hand_size(P0), 2, "the two enchanted ones");
            assert_eq!(t.hand_size(P1), 0, "you draw");
            p1_swings(t, &[theirs]);
            assert_eq!((t.life(P0), t.hand_size(P0)), (17, 2), "you control");
            next_main(t, P0);
            let h = t.hand_size(P0);
            combat(t, &[(b, pl(P1))], &[(w, b)]);
            assert_eq!(t.hand_size(P0), h, "damage to a creature");
            combat_hits_you(t, a, 1);
            assert_eq!(t.hand_size(P0), h + 1, "a player: you too");
        }),
        // "Whenever a creature you control with power greater than its base power deals combat
        // damage to a player, draw a card. This ability triggers only once each turn."
        // "When Ms. Marvel enters, target creature gets +2/+0 until end of turn."
        ("Ms. Marvel, Elastic Ally", |t, n| {
            cr!("208.4b");
            let a = t.battlefield(P0, "Grizzly Bears");
            let g = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Hill Giant");
            t.answer_targets(P0, &[obj(a)]);
            etb(t, P0, n);
            offers(t, &[obj(a), obj(g), obj(theirs)], &[pl(P0)]);
            assert_eq!(t.pt(a), (4, 2));
            hits(t, a, pl(P1), 1);
            assert_eq!(t.hand_size(P0), 0, "noncombat damage");
            swing(t, P1, &[a, g]);
            assert_eq!((t.life(P1), t.hand_size(P0)), (19 - 7, 1));
            assert_eq!(t.hand_size(P1), 0, "you draw");
            // Neither has more than its base power: the Mirror Entity makes that 3.
            next_main(t, P0);
            let me = t.battlefield(P0, "Mirror Entity");
            t.lands(P0, "Wastes", 3);
            t.answer(P0, DecisionKind::X, Answer::Number(3));
            t.activate(P0, me, 0, &[]).expect("Mirror Entity");
            t.resolve_all();
            assert_eq!(t.pt(a), (3, 3));
            let h = t.hand_size(P0);
            swing(t, P1, &[a, g]);
            assert_eq!((t.life(P1), t.hand_size(P0)), (12 - 6, h), "its base power");
            // Both have more: once each turn.
            next_main(t, P0);
            for c in [a, g, theirs] {
                t.g.add_counters(obj(c), "+1/+1", 1, None);
            }
            set_life(t, P1, 20);
            let h = t.hand_size(P0);
            swing(t, P1, &[a, g]);
            assert_eq!((t.life(P1), t.hand_size(P0)), (13, h + 1), "once each turn");
            let mut t2 = TestGame::new(2);
            t2.battlefield(P0, n);
            let theirs = t2.battlefield(P1, "Hill Giant");
            let w2 = t2.battlefield(P1, "Craw Wurm");
            let a = t2.battlefield(P0, "Fencing Ace");
            for c in [a, theirs] {
                t2.g.add_counters(obj(c), "+1/+1", 1, None);
            }
            swing(&mut t2, P1, &[a]);
            assert_eq!(
                (t2.life(P1), t2.hand_size(P0)),
                (16, 1),
                "double strike: once"
            );
            p1_swings(&mut t2, &[theirs]);
            assert_eq!((t2.life(P0), t2.hand_size(P0)), (16, 1), "you control");
            next_main(&mut t2, P0);
            let h = t2.hand_size(P0);
            combat(&mut t2, &[(a, pl(P1))], &[(w2, a)]);
            assert_eq!(t2.hand_size(P0), h, "damage to a creature");
            combat_hits_you(&mut t2, a, 1);
            assert_eq!(t2.hand_size(P0), h + 1, "a player: you too");
        }),
        // "Whenever a Snake you control deals combat damage to a player, you may draw a card."
        // "Other Snake creatures you control get +2/+2."
        ("Seshiro the Anointed", |t, n| {
            cr!("603.5");
            let s = t.battlefield(P0, n);
            let v = t.battlefield(P0, "Coiled Tinviper");
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Coiled Tinviper");
            let w = t.battlefield(P1, "Craw Wurm");
            assert_eq!((t.pt(s), t.pt(v), t.pt(theirs)), ((3, 4), (4, 3), (2, 1)));
            hits(t, v, pl(P1), 1);
            assert_eq!(asked_yes(t, P0), 0, "noncombat damage");
            t.answer_yes(P0, true);
            t.answer_yes(P0, true);
            swing(t, P1, &[s, v, b]);
            assert_eq!(t.life(P1), 19 - 9);
            assert_eq!((asked_yes(t, P0), t.hand_size(P0)), (2, 2), "not the Bears");
            assert_eq!(t.hand_size(P1), 0, "you draw");
            p1_swings(t, &[theirs]);
            assert_eq!((t.life(P0), asked_yes(t, P0)), (18, 2), "you control");
            next_main(t, P0);
            let h = t.hand_size(P0) + 1;
            t.answer_yes(P0, true);
            combat_hits_you(t, v, 1);
            assert_eq!(t.hand_size(P0), h, "a player: you too");
            t.answer_yes(P0, false);
            combat(t, &[(v, pl(P1)), (s, pl(P1))], &[(w, s)]);
            assert_eq!(asked_yes(t, P0), 4, "the unblocked one");
            assert_eq!((t.life(P1), t.hand_size(P0)), (10 - 4, h), "declined");
        }),
        // "Whenever a Sliver deals combat damage to a player, its controller may draw a card."
        ("Synapse Sliver", |t, n| {
            cr!("603.5", "608.2d");
            let s = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Metallic Sliver");
            let w = t.battlefield(P1, "Craw Wurm");
            hits(t, s, pl(P1), 1);
            assert_eq!(asked_yes(t, P0), 0, "noncombat damage");
            t.answer_yes(P0, true);
            swing(t, P1, &[s, b]);
            assert_eq!(t.life(P1), 19 - 5);
            assert_eq!((asked_yes(t, P0), t.hand_size(P0)), (1, 1), "not the Bears");
            // An opponent's Sliver: that player may draw.
            next_main(t, P1);
            let h1 = t.hand_size(P1);
            t.answer_yes(P1, true);
            swing(t, P0, &[theirs]);
            assert_eq!((asked_yes(t, P0), asked_yes(t, P1)), (1, 1));
            assert_eq!((t.hand_size(P0), t.hand_size(P1)), (1, h1 + 1));
            next_main(t, P0);
            let h = t.hand_size(P0);
            t.answer_yes(P0, false);
            swing(t, P1, &[s]);
            assert_eq!((asked_yes(t, P0), t.hand_size(P0)), (2, h), "declined");
            next_main(t, P0);
            combat(t, &[(s, pl(P1))], &[(w, s)]);
            assert_eq!(asked_yes(t, P0), 2, "damage to a creature");
        }),
        // "Whenever a creature you control deals combat damage to a player, you may draw that
        // many cards."
        ("Starwinder", |t, n| {
            cr!("603.5", "120.9");
            let s = t.battlefield(P0, n);
            let g = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let w = t.battlefield(P1, "Wall of Stone");
            t.answer_yes(P0, true);
            combat(t, &[(g, pl(P1)), (s, pl(P1))], &[(w, s)]);
            assert_eq!((t.life(P1), damage(t, w)), (17, 7));
            assert_eq!(
                (asked_yes(t, P0), t.hand_size(P0)),
                (1, 3),
                "the Giant's 3 only"
            );
            assert_eq!(t.hand_size(P1), 0, "you draw");
            p1_swings(t, &[theirs]);
            assert_eq!((t.life(P0), asked_yes(t, P0)), (18, 1), "you control");
            next_main(t, P0);
            hits(t, g, pl(P1), 1);
            assert_eq!(asked_yes(t, P0), 1, "noncombat damage");
            let h = t.hand_size(P0);
            t.answer_yes(P0, false);
            swing(t, P1, &[s]);
            assert_eq!((t.life(P1), t.hand_size(P0)), (9, h), "declined");
            assert_eq!(asked_yes(t, P0), 2);
            t.answer_yes(P0, true);
            combat_hits_you(t, g, 2);
            assert_eq!(t.hand_size(P0), h + 2, "a player: you too");
        }),
        // "Whenever a Ninja you control deals combat damage to a player, reveal the top card of
        // your library and put that card into your hand. Each opponent loses life equal to that
        // card's mana value."
        ("Yuriko, the Tiger's Shadow", |t, n| {
            cr!("701.20a", "202.3e", "119.3");
            ruling!("Yuriko, the Tiger's Shadow", "If a card in a player's library has {X} in its mana cost, X is considered to be 0.");
            *t = TestGame::new(3);
            let y = t.battlefield(P0, n);
            let c = t.battlefield(P0, "Woodland Changeling");
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Woodland Changeling");
            let w = t.battlefield(P1, "Craw Wurm");
            let third = t.library_top(P0, "Shivan Dragon");
            let x = t.library_top(P0, "Blaze");
            let wurm = t.library_top(P0, "Craw Wurm");
            swing(t, P1, &[y, c, b]);
            // 5 combat damage to P1; then 6 for the Craw Wurm and 1 for the Blaze ({X}{R}).
            assert_eq!(lives(t), [20, 8, 13]);
            assert!(is_in(t, wurm, Zone::Hand(P0)) && is_in(t, x, Zone::Hand(P0)));
            assert!(revealed(t, wurm) && revealed(t, x));
            assert!(!revealed(t, third), "one card for each Ninja");
            assert_eq!((t.hand_size(P1), t.hand_size(P2)), (0, 0));
            assert_eq!(t.hand_size(P0), 2, "not for the Bears");
            assert!(is_in(t, third, Zone::Library(P0)));
            p1_swings(t, &[theirs]);
            assert_eq!(lives(t), [18, 8, 13], "an opponent's Ninja");
            // Blocked: no trigger.
            next_main(t, P0);
            let h = t.hand_size(P0);
            combat(t, &[(c, pl(P1))], &[(w, c)]);
            assert_eq!((t.hand_size(P0), lives(t)), (h, vec![18, 8, 13]));
            hits(t, y, pl(P1), 1);
            assert_eq!(
                (t.hand_size(P0), lives(t)),
                (h, vec![18, 7, 13]),
                "noncombat damage"
            );
            t.library_top(P0, "Craw Wurm");
            combat_hits_you(t, y, 1);
            assert_eq!(
                (t.hand_size(P0), lives(t)),
                (h + 1, vec![17, 1, 7]),
                "a player: you too"
            );
        }),
        // "Whenever enchanted creature deals combat damage to an opponent, you may draw a card."
        // "Enchanted creature has fear."
        ("Sleeper's Robe", |t, n| {
            cr!("603.5", "702.36b", "303.4");
            *t = TestGame::new(3);
            let b = t.battlefield(P0, "Grizzly Bears");
            let other = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Hill Giant");
            let art = t.battlefield(P1, "Memnite");
            let black = t.battlefield(P1, "Walking Corpse");
            cast_resolve(t, P0, n, &[obj(b)]);
            cast_resolve(t, P0, n, &[obj(theirs)]);
            assert!(kw(t, b, K::Fear) && !kw(t, other, K::Fear));
            t.answer_yes(P0, true);
            declare(t, &[(b, pl(P1)), (other, pl(P1))]);
            t.advance_to(P0, Step::DeclareAttackers);
            assert!(!t.g.can_block(theirs, b) && t.g.can_block(theirs, other));
            assert!(t.g.can_block(art, b) && t.g.can_block(black, b));
            at(t, P0, Step::EndOfCombat);
            assert_eq!(
                (t.life(P1), t.hand_size(P0)),
                (16, 1),
                "the enchanted one's"
            );
            assert_eq!(t.hand_size(P1), 0, "you draw");
            // The enchanted creature is P1's: you aren't an opponent of yours, P2 is.
            p1_swings(t, &[theirs]);
            assert_eq!((t.life(P0), asked_yes(t, P0)), (17, 1));
            next_main(t, P1);
            let h = t.hand_size(P0);
            t.answer_yes(P0, true);
            swing(t, P2, &[theirs]);
            assert_eq!((t.life(P2), asked_yes(t, P0)), (17, 2));
            assert_eq!(t.hand_size(P0), h + 1, "you draw");
            // Declined; and combat damage to a creature.
            next_main(t, P0);
            let h = t.hand_size(P0);
            t.answer_yes(P0, false);
            swing(t, P1, &[b]);
            assert_eq!((asked_yes(t, P0), t.hand_size(P0)), (3, h), "declined");
            next_main(t, P0);
            hits(t, b, pl(P1), 1);
            assert_eq!(asked_yes(t, P0), 3, "noncombat damage");
            combat(t, &[(b, pl(P1))], &[(black, b)]);
            assert_eq!(asked_yes(t, P0), 3, "a creature");
        }),
        // "Whenever equipped creature deals combat damage to a player, draw a card, then discard
        // a card." / "Equipped creature has flying."
        ("Zephyr Boots", |t, n| {
            cr!("701.9a", "608.2c", "301.5");
            let z = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let other = t.battlefield(P0, "Grizzly Bears");
            let s = t.battlefield(P1, "Serra Angel");
            attach(t, z, b);
            assert!(kw(t, b, K::Flying) && !kw(t, other, K::Flying));
            let kept = t.hand(P0, "Forest");
            t.hand(P1, "Forest");
            let drawn = t.library_top(P0, "Island");
            hits(t, b, pl(P1), 1);
            assert_eq!(
                (t.hand_size(P0), t.graveyard_size(P0)),
                (1, 0),
                "noncombat damage"
            );
            t.answer_choose_moved(P0, &[obj(drawn)]);
            swing(t, P1, &[b, other]);
            assert_eq!(t.life(P1), 19 - 4);
            assert_eq!(last_offered(t).len(), 2, "the card just drawn too");
            assert!(is_in(t, drawn, Zone::Graveyard(P0)));
            assert!(is_in(t, kept, Zone::Hand(P0)));
            assert_eq!((t.hand_size(P0), t.graveyard_size(P0)), (1, 1), "once");
            assert_eq!((t.hand_size(P1), t.graveyard_size(P1)), (1, 0), "only you");
            // Blocked: nothing.
            next_main(t, P0);
            combat_hits_you(t, b, 1);
            assert_eq!(gy(t, P0).len(), 2, "a player: you too");
            let h = t.hand_size(P0);
            combat(t, &[(b, pl(P1))], &[(s, b)]);
            assert_eq!(t.hand_size(P0), h);
            assert_eq!(gy(t, P0).len(), 3, "only the Bears");
        }),
        // "When equipped creature deals combat damage to a player, sacrifice this Equipment. If
        // you do, draw three cards."
        ("Mystery Key", |t, n| {
            cr!("118.12", "701.21a", "301.5");
            let k = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let other = t.battlefield(P0, "Grizzly Bears");
            let w = t.battlefield(P1, "Wall of Stone");
            attach(t, k, b);
            hits(t, b, pl(P1), 1);
            combat(t, &[(b, pl(P1)), (other, pl(P1))], &[(w, b)]);
            assert_eq!((t.life(P1), damage(t, w)), (17, 2));
            assert!(
                t.on_battlefield(k),
                "noncombat; to a creature; another creature"
            );
            next_main(t, P0);
            let (h, h1) = (t.hand_size(P0), t.hand_size(P1));
            swing(t, P1, &[b]);
            assert_eq!(t.zone(k), Zone::Graveyard(P0));
            assert_eq!((t.hand_size(P0), t.hand_size(P1)), (h + 3, h1));
            // It's gone as the ability resolves: it can't be sacrificed.
            let k = t.battlefield(P0, n);
            attach(t, k, b);
            next_main(t, P0);
            let h = t.hand_size(P0);
            declare(t, &[(b, pl(P1))]);
            t.advance_to(P0, Step::CombatDamage);
            t.settle();
            assert_eq!(t.stack_len(), 1);
            moves(t, k, Zone::Exile);
            assert_eq!((t.life(P1), t.hand_size(P0)), (13, h), "if you do");
            let k = t.battlefield(P0, n);
            attach(t, k, b);
            combat_hits_you(t, b, 1);
            assert_eq!(t.hand_size(P0), h + 3, "a player: you too");
        }),
    ]);
}

#[test]
fn life_when_a_creature_you_control_deals_combat_damage() {
    cr!("510.2", "510.3a", "603.2", "603.2c", "119.3");
    cases(&[
        // "Whenever a creature you control deals combat damage to a player, you gain 1 life."
        // "At the beginning of your end step, each opponent loses X life, where X is the amount
        // of life you gained this turn."
        ("Defiling Daemogoth", |t, n| {
            ruling!("Defiling Daemogoth", "The value of X is calculated at the time Defiling Daemogoth's last ability resolves.");
            *t = TestGame::new(3);
            let d = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let c = t.battlefield(P0, "Hill Giant");
            let w = t.battlefield(P1, "Craw Wurm");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            combat(t, &[(d, pl(P1)), (b, pl(P2)), (c, pl(P1))], &[(w, c)]);
            assert_eq!(lives(t), [22, 15, 18], "two of them hit a player");
            hits(t, d, pl(P1), 1);
            assert_eq!(lives(t), [22, 14, 18], "noncombat damage");
            t.advance_to(P0, Step::End);
            t.settle();
            t.g.gain_life(P0, 1);
            t.resolve_all();
            assert_eq!(lives(t), [23, 11, 15], "X is 3 as it resolves");
            p1_swings(t, &[theirs]);
            assert_eq!(lives(t), [21, 11, 15], "you control");
            combat_hits_you(t, b, 2);
            assert_eq!(lives(t), [20, 11, 15], "a player, you too: 1 life");
        }),
        // "Whenever a creature you control deals combat damage, you gain that much life."
        ("Noble Purpose", |t, n| {
            cr!("120.9");
            t.battlefield(P0, n);
            let g = t.battlefield(P0, "Hill Giant");
            let w = t.battlefield(P0, "Craw Wurm");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let other = t.battlefield(P1, "Air Elemental");
            combat(t, &[(g, pl(P1)), (w, pl(P1))], &[(theirs, w)]);
            assert_eq!(lives(t), [29, 17], "3 to a player, 6 to a 2/2");
            hits(t, w, pl(P1), 1);
            assert_eq!(lives(t), [29, 16], "noncombat damage");
            // A blocker of yours, and an opponent's creatures.
            next_main(t, P1);
            let other2 = t.battlefield(P1, "Air Elemental");
            let ox = t.battlefield(P0, "Giant Spider");
            combat(t, &[(other, pl(P0)), (other2, pl(P0))], &[(ox, other)]);
            assert_eq!(lives(t), [27, 16], "less 4, and your blocker's 2");
            // A trampler hits a creature and a player at once: one trigger, for all of it.
            next_main(t, P0);
            let d = t.battlefield(P0, "Colossal Dreadmaw");
            let small = t.battlefield(P1, "Grizzly Bears");
            declare(t, &[(d, pl(P1))]);
            block(t, P1, &[(small, d)]);
            t.advance_to(P0, Step::CombatDamage);
            t.settle();
            assert_eq!((t.stack_len(), t.life(P1)), (1, 12));
            t.resolve_all();
            assert_eq!(lives(t), [33, 12], "2 to the Bears and 4 to P1");
        }),
    ]);
}

#[test]
fn when_a_permanent_is_dealt_damage() {
    cr!("120.3e", "603.2", "120.4b");
    cases(&[
        // "Whenever a creature an opponent controls is dealt excess noncombat damage, amass Orcs
        // X, where X is that excess damage."
        ("Fall of Cair Andros", |t, n| {
            cr!("120.10", "701.47a", "704.5g");
            ruling!(
                "Fall of Cair Andros",
                "damage already marked on the creature is taken into account"
            );
            ruling!(
                "Fall of Cair Andros",
                "Then you choose an Army creature you control and put N +1/+1 counters on it."
            );
            *t = TestGame::new(3);
            t.battlefield(P0, n);
            let w = t.battlefield(P0, "Craw Wurm");
            let g = t.battlefield(P1, "Hill Giant");
            let mine = t.battlefield(P0, "Elite Vanguard");
            bolt(t, P0, obj(g));
            bolt(t, P0, obj(mine));
            let b = t.battlefield(P1, "Grizzly Bears");
            combat(t, &[(w, pl(P1))], &[(b, w)]);
            assert!(!t.on_battlefield(g) && !t.on_battlefield(mine) && !t.on_battlefield(b));
            assert_eq!(
                all_tokens(t, P0).len(),
                0,
                "exactly lethal; your own creature; combat damage"
            );
            let pw = t.battlefield(P1, "Ajani Goldmane");
            hits(t, w, obj(pw), 6);
            assert_eq!(all_tokens(t, P0).len(), 0, "a planeswalker");
            // 2 marked, then 3 on a 6/4: 1 excess.
            let x = t.battlefield(P1, "Craw Wurm");
            cast_resolve(t, P0, "Shock", &[obj(x)]);
            assert_eq!(all_tokens(t, P0).len(), 0);
            bolt(t, P1, obj(x));
            let a = assert_tokens(
                t,
                P0,
                1,
                "Orc",
                Some((1, 1)),
                &[Color::Black],
                CardType::Creature,
            )[0];
            assert!(t.obj_now(a).chars.has_subtype("Army"));
            assert_eq!(t.counters(a, "+1/+1"), 1);
            // 7 on a 2/2: 5 more counters on that Army.
            let b = t.battlefield(P2, "Grizzly Bears");
            let f = t.named_on_battlefield(n)[0];
            t.lands(P0, "Mountain", 8);
            act(t, P0, f, "deals 7 damage", &[obj(b)]).expect("its ability");
            t.resolve_all();
            assert_eq!(all_tokens(t, P0), [a]);
            assert_eq!((t.pt(a), t.counters(a, "+1/+1")), ((6, 6), 6));
        }),
        // "Whenever a creature you control is dealt damage, you may have The Sensational She-Hulk
        // deal that much damage to any target. Do this only once each turn."
        // Jennifer Walters: "{3}{G}{W}{W}: Transform Jennifer Walters. Activate only as a
        // sorcery."
        ("Jennifer Walters // The Sensational She-Hulk", |t, n| {
            cr!("603.2h", "603.5", "115.4");
            let s = t.battlefield(P0, n);
            let w = t.battlefield(P0, "Ancient Brontodon");
            let theirs = t.battlefield(P1, "Ancient Brontodon");
            let pw = t.battlefield(P0, "Ajani Goldmane");
            let r = t.battlefield(P1, "Sol Ring");
            t.lands(P0, "Wastes", 3);
            t.lands(P0, "Plains", 2);
            t.battlefield(P0, "Forest");
            act(t, P0, s, "transform", &[]).expect("Jennifer Walters's ability");
            t.resolve_all();
            assert_eq!(
                (t.obj_now(s).chars.name.as_str(), t.pt(s)),
                ("The Sensational She-Hulk", (6, 6))
            );
            let src = t.battlefield(P1, "Rod of Ruin");
            hits(t, src, obj(theirs), 1);
            hits(t, src, obj(pw), 1);
            hits(t, src, pl(P0), 1);
            assert_eq!(aimed(t), 0, "a creature you control");
            // Declined: it can still be done this turn.
            t.answer_targets(P0, &[pl(P1)]);
            t.answer_yes(P0, false);
            hits(t, src, obj(w), 2);
            offers(
                t,
                &[pl(P0), pl(P1), obj(s), obj(theirs), obj(pw)],
                &[obj(r)],
            );
            assert_eq!((asked_yes(t, P0), t.life(P1)), (1, 20), "declined");
            t.answer_targets(P0, &[pl(P1)]);
            t.answer_yes(P0, true);
            hits(t, src, obj(w), 3);
            assert_eq!(t.life(P1), 17, "that much");
            // Done: not again this turn.
            hits(t, src, obj(w), 1);
            hits(t, src, obj(s), 1);
            assert_eq!((aimed(t), t.life(P1)), (2, 17), "once each turn");
            // The next turn, for herself.
            next_turn(t);
            t.answer_targets(P0, &[obj(theirs)]);
            t.answer_yes(P0, true);
            hits(t, src, obj(s), 4);
            assert_eq!((aimed(t), damage(t, theirs)), (3, 4));
            // Damage from two blockers at once: one trigger, for the total.
            next_main(t, P0);
            let x = t.battlefield(P1, "Hill Giant");
            let y = t.battlefield(P1, "Grizzly Bears");
            declare(t, &[(w, pl(P1))]);
            block(t, P1, &[(x, w), (y, w)]);
            t.answer_targets(P0, &[pl(P1)]);
            t.answer_yes(P0, true);
            t.advance_to(P0, Step::CombatDamage);
            t.settle();
            assert_eq!((damage(t, w), t.stack_len()), (5, 1));
            t.resolve_all();
            assert_eq!(t.life(P1), 12, "3 and 2");
        }),
        // Howlpack Avenger: "Whenever a permanent you control is dealt damage, this creature deals
        // that much damage to any target." / "Nightbound"
        ("Ill-Tempered Loner // Howlpack Avenger", |t, n| {
            cr!("115.4", "120.3c", "120.3h", "608.2h");
            ruling!("Ill-Tempered Loner // Howlpack Avenger", "The triggered ability on each face still works even if that damage causes this creature to die.");
            t.g.set_day(false);
            let a = back_face(t, P0, n);
            assert_eq!(
                (t.obj_now(a).chars.name.as_str(), t.pt(a)),
                ("Howlpack Avenger", (4, 4))
            );
            let w = t.battlefield(P0, "Ancient Brontodon");
            let u = t.battlefield(P0, "Ugin, the Spirit Dragon");
            let siege = t.battlefield(P0, "Invasion of Tarkir");
            let theirs = t.battlefield(P1, "Ancient Brontodon");
            let their_pw = t.battlefield(P1, "Ajani Goldmane");
            let src = t.battlefield(P1, "Rod of Ruin");
            hits(t, src, obj(theirs), 1);
            hits(t, src, obj(their_pw), 1);
            hits(t, src, pl(P0), 1);
            assert_eq!(aimed(t), 0, "a permanent you control");
            t.answer_targets(P0, &[pl(P1)]);
            hits(t, src, obj(w), 3);
            offers(
                t,
                &[
                    pl(P0),
                    pl(P1),
                    obj(a),
                    obj(theirs),
                    obj(their_pw),
                    obj(siege),
                ],
                &[obj(src)],
            );
            assert_eq!(t.life(P1), 17);
            t.answer_targets(P0, &[pl(P1)]);
            hits(t, src, obj(u), 2);
            assert_eq!(
                (t.counters(u, "loyalty"), t.life(P1)),
                (5, 15),
                "a planeswalker"
            );
            t.answer_targets(P0, &[obj(theirs)]);
            hits(t, src, obj(siege), 4);
            assert_eq!(t.counters(siege, "defense"), 1);
            assert_eq!(damage(t, theirs), 5, "a battle: 4 more");
            // Two sources at once: one trigger, for the total.
            let x = t.battlefield(P1, "Hill Giant");
            let y = t.battlefield(P1, "Grizzly Bears");
            set_life(t, P1, 20);
            declare(t, &[(w, pl(P1))]);
            block(t, P1, &[(x, w), (y, w)]);
            t.answer_targets(P0, &[pl(P1)]);
            t.advance_to(P0, Step::CombatDamage);
            t.settle();
            assert_eq!(t.stack_len(), 1);
            t.resolve_all();
            assert_eq!((aimed(t), t.life(P1)), (4, 15), "3 and 2");
            // Damage that kills it.
            t.answer_targets(P0, &[pl(P1)]);
            hits(t, src, obj(a), 5);
            assert!(!t.on_battlefield(a));
            assert_eq!((aimed(t), t.life(P1)), (5, 10));
            // The front face, by day, is dealt damage that kills it.
            let mut t = TestGame::new(2);
            t.g.set_day(true);
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let src = t.battlefield(P1, "Rod of Ruin");
            hits(&mut t, src, obj(b), 1);
            assert_eq!(aimed(&t), 0, "another permanent of yours");
            t.answer_targets(P0, &[pl(P1)]);
            hits(&mut t, src, obj(c), 5);
            assert!(!t.on_battlefield(c));
            assert_eq!((aimed(&t), lives(&t)), (1, vec![20, 15]));
        }),
        // "As this enchantment enters, choose black or red."
        // "Whenever a creature of the chosen color deals damage to you or a white creature you
        // control, this enchantment deals that much damage to that creature."
        // "At the beginning of your upkeep, sacrifice this enchantment unless you pay {1}{W}."
        ("Mangara's Equity", |t, n| {
            cr!("614.1c", "608.2k", "118.12a");
            const RED: usize = 1;
            t.answer(P0, DecisionKind::Option, Answer::Index(RED));
            let e = etb(t, P0, n);
            let opts: Vec<String> = last_options(t).iter().map(|o| o.to_lowercase()).collect();
            assert_eq!(opts, ["black", "red"]);
            let red = t.battlefield(P1, "Wall of Stone");
            let black = t.battlefield(P1, "Sibsig Host");
            let green = t.battlefield(P1, "Craw Wurm");
            let their_white = t.battlefield(P1, "Pillarfield Ox");
            let white = t.battlefield(P0, "Indomitable Ancients");
            let not_white = t.battlefield(P0, "Ancient Brontodon");
            hits(t, red, pl(P0), 3);
            assert_eq!((t.life(P0), damage(t, red)), (17, 3), "to you");
            hits(t, red, obj(white), 2);
            assert_eq!(
                (damage(t, white), damage(t, red)),
                (2, 5),
                "a white creature"
            );
            // None of these.
            hits(t, red, obj(not_white), 1);
            hits(t, red, obj(their_white), 1);
            hits(t, red, pl(P1), 1);
            assert_eq!(damage(t, red), 5);
            hits(t, black, pl(P0), 1);
            hits(t, green, obj(white), 1);
            assert_eq!(
                (damage(t, black), damage(t, green)),
                (0, 0),
                "of the chosen color"
            );
            bolt(t, P1, pl(P0));
            assert_eq!(lives(t), [13, 19], "a red spell isn't a creature");
            let chandra = t.battlefield(P1, "Chandra Nalaar");
            hits(t, chandra, obj(white), 1);
            hits(t, chandra, pl(P0), 1);
            assert_eq!(t.counters(chandra, "loyalty"), 6, "nor a red planeswalker");
            set_life(t, P0, 13);
            let ajani = t.battlefield(P0, "Ajani Goldmane");
            hits(t, red, obj(ajani), 1);
            assert_eq!(damage(t, red), 5, "nor is a white planeswalker");
            // Your upkeep: paid, then declined.
            t.battlefield(P0, "Plains");
            t.battlefield(P0, "Wastes");
            t.answer_yes(P0, true);
            at(t, P0, Step::Upkeep);
            assert!(t.on_battlefield(e));
            t.answer_yes(P0, false);
            at(t, P1, Step::Upkeep);
            at(t, P0, Step::Upkeep);
            assert!(!t.on_battlefield(e));
            // Black chosen instead: a combat damage case, and the red Wall is spared.
            t.answer(P0, DecisionKind::Option, Answer::Index(0));
            etb(t, P0, n);
            next_main(t, P1);
            swing(t, P0, &[black]);
            assert_eq!((t.life(P0), damage(t, black)), (11, 2));
            hits(t, red, pl(P0), 1);
            assert_eq!(damage(t, red), 0);
        }),
        // "Whenever an Archer you control deals damage to a creature, you may pay {2}. If you do,
        // draw a card."
        ("Ohabi Caleria", |t, n| {
            cr!("118.12", "118.3", "603.5");
            t.battlefield(P0, n);
            let a = t.battlefield(P0, "Elvish Archers");
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Elvish Archers");
            let w = t.battlefield(P1, "Ancient Brontodon");
            t.lands(P0, "Wastes", 2);
            // First strike: the Archers' damage is dealt before they die.
            t.answer_yes(P0, true);
            combat(t, &[(a, pl(P1))], &[(w, a)]);
            assert_eq!(
                (t.hand_size(P0), untapped(t, P0, "Wastes")),
                (1, 0),
                "paid {{2}}"
            );
            assert_eq!(t.hand_size(P1), 0, "you draw");
            next_main(t, P0);
            let a = t.battlefield(P0, "Elvish Archers");
            let q = asked_yes(t, P0);
            let h = t.hand_size(P0);
            hits(t, b, obj(w), 1);
            hits(t, theirs, obj(w), 1);
            hits(t, a, pl(P1), 1);
            let pw = t.battlefield(P1, "Ajani Goldmane");
            hits(t, a, obj(pw), 1);
            assert_eq!(
                asked_yes(t, P0),
                q,
                "not an Archer; not yours; damage to a player or a planeswalker"
            );
            t.answer_yes(P0, false);
            hits(t, a, obj(b), 1);
            assert_eq!(asked_yes(t, P0), q + 1, "any creature, any damage");
            assert_eq!(
                (t.hand_size(P0), untapped(t, P0, "Wastes")),
                (h, 2),
                "declined"
            );
            // {2} can't be paid with one land.
            let w1 = t.named_on_battlefield("Wastes")[0];
            t.g.tap(w1);
            t.answer_yes(P0, true);
            hits(t, a, obj(w), 1);
            t.clear_answers();
            assert_eq!(
                (t.hand_size(P0), untapped(t, P0, "Wastes")),
                (h, 1),
                "it can't be paid"
            );
        }),
    ]);
}

#[test]
fn when_a_source_you_control_deals_noncombat_damage_to_an_opponent() {
    cr!("120.2a", "120.2b", "603.2");
    cases(&[
        // "Whenever a source you control deals noncombat damage to an opponent, you draw that
        // many cards."
        ("Niv-Mizzet, Visionary", |t, n| {
            cr!("121.1");
            *t = TestGame::new(3);
            let v = t.battlefield(P0, n);
            let g = t.battlefield(P1, "Craw Wurm");
            bolt(t, P0, pl(P1));
            assert_eq!(t.hand_size(P0), 3);
            hits(t, v, pl(P2), 2);
            assert_eq!(t.hand_size(P0), 5);
            // An opponent's source; you; a creature; combat damage.
            bolt(t, P1, pl(P2));
            bolt(t, P0, pl(P0));
            bolt(t, P0, obj(g));
            swing(t, P1, &[v]);
            assert_eq!(lives(t), [17, 12, 15]);
            assert_eq!([P0, P1, P2].map(|p| t.hand_size(p)), [5, 0, 0]);
        }),
        // "Whenever a source you control deals noncombat damage to an opponent, this creature
        // deals that much damage to target creature or planeswalker that player controls."
        ("Chandra's Incinerator", |t, n| {
            cr!("115.1", "120.3c");
            ruling!("Chandra's Incinerator", "Any other damage is noncombat damage, even if it's dealt during a combat phase by an attacking or blocking creature.");
            *t = TestGame::new(3);
            let i = t.battlefield(P0, n);
            let w1 = t.battlefield(P1, "Ancient Brontodon");
            let u1 = t.battlefield(P1, "Ugin, the Spirit Dragon");
            let w2 = t.battlefield(P2, "Ancient Brontodon");
            let r = t.battlefield(P1, "Sol Ring");
            t.answer_targets(P0, &[pl(P1)]);
            t.answer_targets(P0, &[obj(w1)]);
            cast_resolve(t, P0, "Lightning Bolt", &[]);
            // (The Bolt's own target choice was the first.)
            offers(t, &[obj(w1), obj(u1)], &[obj(w2), obj(i), obj(r), pl(P1)]);
            assert_eq!((aimed(t), damage(t, w1)), (2, 3));
            t.answer_targets(P0, &[obj(u1)]);
            hits(t, i, pl(P1), 2);
            assert_eq!(t.counters(u1, "loyalty"), 5);
            // An attacking creature's ability deals noncombat damage; then its combat damage.
            let e = t.battlefield(P0, "Shivan Hellkite");
            t.lands(P0, "Mountain", 2);
            declare(t, &[(i, pl(P2)), (e, pl(P2))]);
            t.advance_to(P0, Step::DeclareAttackers);
            t.answer_targets(P0, &[pl(P2)]);
            t.answer_targets(P0, &[obj(w2)]);
            assert!(t.g.is_attacking(e));
            t.activate(P0, e, 0, &[]).expect("the Hellkite");
            t.resolve_all();
            offers(t, &[obj(w2)], &[obj(w1), obj(u1)]);
            assert_eq!(damage(t, w2), 1);
            let k = aimed(t);
            at(t, P0, Step::EndOfCombat);
            assert_eq!((t.life(P2), aimed(t)), (19 - 11, k), "combat damage");
            bolt(t, P1, pl(P2));
            hits(t, i, pl(P0), 1);
            hits(t, i, obj(w1), 1);
            assert_eq!(aimed(t), k, "an opponent's source; you; a creature");
        }),
    ]);
}

#[test]
fn damage_when_a_creature_attacks_or_becomes_tapped() {
    cr!("508.1m", "603.2", "603.2e", "120.3a", "120.3e");
    cases(&[
        // Defiant Thundermaw: "Whenever a Dragon you control attacks, it deals 2 damage to any
        // target." / "Flying, trample"
        ("Invasion of Tarkir // Defiant Thundermaw", |t, n| {
            cr!("115.4", "702.90b", "120.3d");
            let d = back_face(t, P0, n);
            assert_eq!(
                (t.obj_now(d).chars.name.as_str(), t.pt(d)),
                ("Defiant Thundermaw", (4, 4))
            );
            let inf = t.battlefield(P0, "Skithiryx, the Blight Dragon");
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Shivan Dragon");
            let w = t.battlefield(P1, "Ancient Brontodon");
            let r = t.battlefield(P1, "Sol Ring");
            // The attacking Dragon deals it: Skithiryx has infect.
            t.answer_targets(P0, &[obj(w)]);
            swing(t, P1, &[inf, b]);
            offers(t, &[obj(w), obj(theirs), obj(b), pl(P0), pl(P1)], &[obj(r)]);
            assert_eq!(aimed(t), 1, "not for the Bears");
            assert_eq!((damage(t, w), t.pt(w)), (0, (7, 7)), "two -1/-1 counters");
            assert_eq!((t.life(P1), poison(t, P1)), (18, 4));
            // Itself.
            next_main(t, P0);
            t.answer_targets(P0, &[pl(P1)]);
            swing(t, P1, &[d]);
            assert_eq!((t.life(P1), aimed(t)), (12, 2));
            p1_swings(t, &[theirs]);
            assert_eq!((t.life(P0), aimed(t)), (15, 2), "you control");
        }),
        // "Whenever equipped creature attacks, it deals damage equal to its power to target
        // creature defending player controls."
        ("Lothlórien Blade", |t, n| {
            cr!("508.5", "301.5", "702.15b", "608.2h");
            *t = TestGame::new(3);
            let bl = t.battlefield(P0, n);
            let a = t.battlefield(P0, "Changeling Hero");
            let other = t.battlefield(P0, "Craw Wurm");
            let w1 = t.battlefield(P1, "Ancient Brontodon");
            let w2 = t.battlefield(P2, "Ancient Brontodon");
            let pw = t.battlefield(P2, "Ajani Goldmane");
            t.lands(P0, "Wastes", 2);
            // The Hero is an Elf: "Equip Elf {2}".
            t.activate(P0, bl, 0, &[obj(a)]).expect("equip Elf");
            t.resolve_all();
            offers(t, &[obj(a)], &[obj(other), obj(w1)]);
            assert_eq!(untapped(t, P0, "Wastes"), 0);
            t.g.add_counters(obj(a), "+1/+1", 1, None);
            t.answer_targets(P0, &[obj(w2)]);
            declare(t, &[(a, pl(P2)), (other, pl(P1))]);
            at(t, P0, Step::DeclareAttackers);
            offers(t, &[obj(w2)], &[obj(w1), obj(other), obj(pw), pl(P2)]);
            assert_eq!(aimed(t), 2, "one trigger: the equipped creature");
            assert_eq!(damage(t, w2), 5, "its power");
            assert_eq!(lives(t), [25, 20, 20], "it deals the damage: lifelink");
        }),
        // "Whenever equipped creature becomes tapped, it deals 1 damage to each opponent."
        // "Equipped creature gets +1/+0 and has reach."
        ("Hawkeye's Bow", |t, n| {
            cr!("301.5", "702.15b");
            *t = TestGame::new(3);
            let e = t.battlefield(P0, n);
            let a = t.battlefield(P0, "Changeling Hero");
            let other = t.battlefield(P0, "Grizzly Bears");
            attach(t, e, a);
            assert_eq!((t.pt(a), kw(t, a, K::Reach)), ((5, 4), true));
            t.g.tap(other);
            t.resolve_all();
            assert_eq!(lives(t), [20, 20, 20], "not the equipped creature");
            t.g.tap(a);
            t.resolve_all();
            assert_eq!(lives(t), [22, 19, 19], "it deals the damage: lifelink");
            t.g.tap(a);
            t.g.untap(a);
            t.resolve_all();
            assert_eq!(lives(t), [22, 19, 19], "already tapped; untapped");
            // Attacking taps it.
            swing(t, P1, &[a]);
            assert_eq!(lives(t), [29, 13, 18]);
        }),
    ]);
}
