//! Structure-coverage tests (item `verified-gap-4`): abilities that trigger when a creature
//! (or Vehicle) attacks and grant a keyword if a condition is true, if a clash is won, or if
//! its controller pays or sacrifices something. Each case has a near miss of the condition
//! (and makes it false before the ability resolves), or both pays and declines (or can't
//! pay), shows what the keyword does in combat, and that it's gone the next turn.

use super::vg4k_common::*;

const JUMP_START: CastMethod = CastMethod::Keyword(K::JumpStart);

/// P0's `other` attacks alone, and nothing triggers; then it's P0's next turn.
fn someone_else(t: &mut TestGame, other: ObjectId) {
    attack_n(t, &[other], 0);
    my_next(t);
}

#[test]
fn it_attacks_and_if_a_condition_is_true() {
    cr!("508.3a", "603.4", "611.2a", "514.2");
    cases(&[
        // "Whenever this creature attacks, if another creature entered the battlefield under
        // your control this turn, this creature gains flying until end of turn."
        ("Waterspout Warden", |t, n| {
            cr!("702.9b");
            let b = board(t);
            let hawk = t.battlefield(P1, "Suntail Hawk");
            my_next(t);
            // It entered this turn itself; so did a noncreature and a creature of P1's.
            let fervor = t.battlefield(P0, "Fervor");
            let c = enters(t, P0, n, 0);
            enters(t, P0, "Sol Ring", 0);
            enters(t, P1, "Memnite", 0);
            attack_n(t, &[c], 0);
            assert!(legal_block(t, &[(b.theirs, c)]));
            vanish(t, fervor);
            my_next(t);
            let m = enters(t, P0, "Memnite", 0);
            attack_n(t, &[b.mine], 0);
            my_next(t);
            attack_n(t, &[c], 0);
            my_next(t);
            // It needn't stay.
            let m2 = enters(t, P0, "Memnite", 0);
            attack_n(t, &[c, b.mine], 1);
            vanish(t, m2);
            t.resolve_all();
            is(t, c, (3, 2), &[K::Flying]);
            are(t, &[(b.mine, (2, 2)), (m, (1, 1))]);
            airborne(t, c, b.theirs, hawk);
            over(t, c, (3, 2), &[]);
        }),
        // "Trample. Formidable — Whenever this creature attacks, if creatures you control have
        // total power 8 or greater, this creature gains first strike until end of turn."
        ("Sabertooth Outrider", |t, n| {
            cr!("207.2c", "702.7b");
            let c = t.battlefield(P0, n);
            let b = board(t);
            t.battlefield(P1, "Craw Wurm");
            t.battlefield(P0, "Memnite");
            // (An uncrewed Vehicle, 8/6, isn't a creature.)
            t.battlefield(P0, "Aradara Express");
            // 4 + 2 + 1.
            attack_n(t, &[c], 0);
            my_next(t);
            let m = t.battlefield(P0, "Memnite");
            // 4 + 2 + 1 + 1 - 1.
            ruling!("Sabertooth Outrider", "If you control a creature with power less than 0, use its actual power when calculating the total power of creatures you control.");
            let r = t.battlefield(P0, "Char-Rumbler");
            assert_eq!(t.pt(r), (-1, 3));
            attack_n(t, &[c], 0);
            my_next(t);
            vanish(t, r);
            attack_n(t, &[c], 1);
            vanish(t, m);
            t.resolve_all();
            ruling!("Sabertooth Outrider", "If, at that time, the total power of creatures you control is no longer 8 or greater, the ability will have no effect.");
            is(t, c, (4, 2), &[K::Trample]);
            my_next(t);
            let m = t.battlefield(P0, "Memnite");
            attack_n(t, &[b.mine], 0);
            my_next(t);
            attacks(t, &[c], 1);
            is(t, c, (4, 2), &[K::Trample, K::FirstStrike]);
            is(t, m, (1, 1), &[]);
            assert_eq!(trampled(t, c, b.theirs, 3), 1);
            assert!(!t.on_battlefield(b.theirs));
            assert_eq!(damage(t, c), 0, "the Giant died first");
            over(t, c, (4, 2), &[K::Trample]);
        }),
        // "Whenever this creature attacks, if defending player controls no Glimmer creatures, it
        // gains menace and deathtouch until end of turn."
        ("Fear of the Dark", |t, n| {
            cr!("508.5", "702.111b", "702.2b");
            *t = TestGame::new(3);
            let c = t.battlefield(P0, n);
            let b = board(t);
            t.battlefield(P0, "Inquisitive Glimmer");
            let g = t.battlefield(P1, "Inquisitive Glimmer");
            let walker = t.battlefield(P1, "Ajani Goldmane");
            attack_as(t, &[(c, pl(P1))], 0);
            my_next(t);
            attack_as(t, &[(c, obj(walker))], 0);
            my_next(t);
            // P2 controls none. (A Firdoch Core is a Glimmer, but not a creature.)
            t.battlefield(P2, "Firdoch Core");
            attack_as(t, &[(c, pl(P2)), (b.mine, pl(P2))], 1);
            t.resolve_all();
            is(t, c, (5, 5), &[K::Menace, K::Deathtouch]);
            is(t, b.mine, (2, 2), &[]);
            over(t, c, (5, 5), &[]);
            // Nor does P1 now, but then again as the ability resolves.
            vanish(t, g);
            my_next(t);
            attack_as(t, &[(c, pl(P1))], 1);
            let g = t.battlefield(P1, "Inquisitive Glimmer");
            t.resolve_all();
            is(t, c, (5, 5), &[]);
            vanish(t, g);
            my_next(t);
            let wurm = t.battlefield(P1, "Craw Wurm");
            attack_as(t, &[(c, pl(P1))], 1);
            t.resolve_all();
            menacing(t, c, b.theirs, wurm);
            t.answer(P0, DecisionKind::Damage, Answer::Numbers(vec![4, 1]));
            fight(t, &[(b.theirs, c), (wurm, c)]);
            assert!(!t.on_battlefield(b.theirs) && !t.on_battlefield(wurm));
        }),
        // "Pack tactics — Whenever this creature attacks, if you attacked with creatures with
        // total power 6 or greater this combat, this creature gains first strike until end of
        // turn."
        ("Hobgoblin Captain", |t, n| {
            cr!("207.2c", "702.7b");
            let c = t.battlefield(P0, n);
            let b = board(t);
            let giant = t.battlefield(P0, "Hill Giant");
            t.battlefield(P0, "Craw Wurm");
            let m = t.battlefield(P0, "Memnite");
            // 3 + 2; the Wurm isn't attacking.
            attack_n(t, &[c, b.mine], 0);
            my_next(t);
            attack_n(t, &[giant, b.mine, m], 0);
            my_next(t);
            attack_n(t, &[c, giant], 1);
            t.resolve_all();
            is(t, c, (3, 1), &[K::FirstStrike]);
            is(t, giant, (3, 3), &[]);
            fight(t, &[(b.theirs, c)]);
            assert!(!t.on_battlefield(b.theirs));
            assert_eq!(damage(t, c), 0, "a 3/1 beats a 3/3");
            over(t, c, (3, 1), &[]);
            // Each combat counts for itself: 6 the turn before, now 5.
            my_next(t);
            attack_n(t, &[c, b.mine], 0);
            my_next(t);
            // 3 + 2 + 1.
            attacks(t, &[c, b.mine, m], 1);
            is(t, c, (3, 1), &[K::FirstStrike]);
        }),
        // "Dragon spells you cast cost {1} less to cast. Whenever Nogi attacks, if you control
        // three or more Dragons, until end of turn, Nogi becomes a Dragon with base power and
        // toughness 5/5 and gains flying."
        ("Nogi, Draco-Zealot", |t, n| {
            cr!("205.1a", "613.1d", "613.4b", "702.9b");
            let c = t.battlefield(P0, n);
            let b = board(t);
            let hawk = t.battlefield(P1, "Suntail Hawk");
            let d = t.battlefield(P0, "Chardalyn Dragon");
            t.battlefield(P0, "Henge Guardian");
            t.battlefield(P1, "Chardalyn Dragon");
            attack_n(t, &[c], 0);
            my_next(t);
            let d3 = t.battlefield(P0, "Chardalyn Dragon");
            attack_n(t, &[d], 0);
            my_next(t);
            attack_n(t, &[c], 1);
            vanish(t, d3);
            t.resolve_all();
            is(t, c, (3, 3), &[]);
            my_next(t);
            t.battlefield(P0, "Chardalyn Dragon");
            with_p1p1_on(t, c, 1);
            let creature = [CardType::Creature];
            assert!(has_types(t, c, &creature, &["Kobold", "Shaman"]));
            attacks(t, &[c, b.mine], 1);
            is(t, c, (6, 6), &[K::Flying]);
            assert!(has_types(t, c, &creature, &["Dragon"]));
            assert!(t.obj(c).chars.is_legendary());
            is(t, b.mine, (2, 2), &[]);
            airborne(t, c, b.theirs, hawk);
            let life = t.life(P1);
            fight(t, &[(b.theirs, b.mine)]);
            assert_eq!(t.life(P1), life - 6);
            over(t, c, (4, 4), &[]);
            assert!(has_types(t, c, &creature, &["Kobold", "Shaman"]));
        }),
        // "Whenever this creature attacks, clash with an opponent. If you win, target creature
        // gains double strike until end of turn."
        ("Springjack Knight", |t, n| {
            cr!("603.3d", "701.30a", "701.30b", "701.30c", "701.30d", "702.4b");
            *t = TestGame::new(3);
            let c = t.battlefield(P0, n);
            let b = board(t);
            someone_else(t, b.mine);
            // P0 clashes with P2, who reveals less than P1 would; P0 keeps its card on top.
            let top = t.library_top(P0, "Hill Giant");
            let p1t = t.library_top(P1, "Craw Wurm");
            let p2t = t.library_top(P2, "Grizzly Bears");
            aim(t, b.mine);
            attack_n(t, &[c, b.mine], 1);
            only_targets(t, &[c, b.mine, b.theirs]);
            t.answer_choose(P0, &[pl(P2)]);
            may(t, false);
            t.answer_yes(P2, true);
            t.resolve_all();
            assert!(exactly(&last_offered(t), &[pl(P1), pl(P2)]));
            assert_eq!([top, p1t, p2t].map(|x| revealed(t, x)), [true, false, true]);
            is(t, b.mine, (2, 2), &[K::DoubleStrike]);
            is(t, c, (2, 1), &[]);
            assert_eq!(top, *t.g.player(P0).library.last().unwrap());
            assert_eq!(
                t.g.current(p2t),
                t.g.player(P2).library[0],
                "put on the bottom"
            );
            let life = t.life(P1);
            end_combat(t);
            assert_eq!(t.life(P1), life - 2 - 4);
            over(t, b.mine, (2, 2), &[]);
            t.clear_answers();
            // The same mana value: no one wins. Then P0 loses.
            for (theirs, i) in [("Hill Giant", 0), ("Craw Wurm", 1)] {
                my_next(t);
                t.library_top(P0, "Hill Giant");
                t.library_top(P1, theirs);
                aim(t, b.mine);
                attack_n(t, &[c, b.mine], 1);
                t.answer_choose(P0, &[pl(P1)]);
                t.resolve_all();
                is(t, b.mine, (2, 2), &[]);
                assert_eq!(aimed(t), i + 2);
                t.clear_answers();
            }
        }),
    ]);
}

#[test]
fn it_attacks_and_you_may_pay_mana_or_energy() {
    cr!("508.3a", "118.12", "608.2d", "611.2a", "514.2");
    cases(&[
        // "Whenever this creature attacks, you may pay {1}. If you do, it gains indestructible
        // until end of turn."
        ("Estwald Shieldbasher", |t, n| {
            cr!("702.12b");
            let c = t.battlefield(P0, n);
            let b = board(t);
            // P1 could pay too.
            t.battlefield(P1, "Wastes");
            tap(t, b.ring);
            attacks(t, &[c], 1);
            is(t, c, (4, 2), &[]);
            t.clear_answers();
            let w = t.battlefield(P0, "Wastes");
            my_next(t);
            tap(t, b.ring);
            someone_else(t, b.mine);
            tap(t, b.ring);
            let q = asked_yes(t, P0);
            may(t, false);
            attacks(t, &[c], 1);
            assert_eq!(asked_yes(t, P0), q + 1);
            is(t, c, (4, 2), &[]);
            assert!(!tapped(t, w));
            my_next(t);
            tap(t, b.ring);
            may(t, true);
            attacks(t, &[c, b.mine], 1);
            assert!(tapped(t, w), "{{1}} was paid");
            is(t, c, (4, 2), &[K::Indestructible]);
            is(t, b.mine, (2, 2), &[]);
            fight(t, &[(b.theirs, c)]);
            assert!(t.on_battlefield(c), "3 damage to a 4/2");
            assert!(!t.on_battlefield(b.theirs));
            assert_eq!(asked_yes(t, P1), 0);
            over(t, c, (4, 2), &[]);
        }),
        // "Devoid. Flying. Whenever this creature attacks, you may pay {C}. If you do, another
        // target creature gains flying until end of turn."
        ("Gravity Negator", |t, n| {
            cr!("603.3d", "107.4c", "702.9b");
            let c = t.battlefield(P0, n);
            let b = board(t);
            vanish(t, b.ring);
            // P1 could pay too.
            t.battlefield(P1, "Wastes");
            let hawk = t.battlefield(P1, "Suntail Hawk");
            someone_else(t, b.mine);
            // Colored mana doesn't pay for {C}.
            let island = t.battlefield(P0, "Island");
            aim(t, b.mine);
            may(t, true);
            attacks(t, &[c, b.mine], 1);
            is(t, b.mine, (2, 2), &[]);
            assert!(!tapped(t, island));
            t.clear_answers();
            my_next(t);
            let w = t.battlefield(P0, "Wastes");
            let q = asked_yes(t, P0);
            aim(t, b.mine);
            may(t, false);
            attacks(t, &[c, b.mine], 1);
            assert_eq!(asked_yes(t, P0), q + 1);
            is(t, b.mine, (2, 2), &[]);
            my_next(t);
            aim(t, b.mine);
            may(t, true);
            attack_n(t, &[c, b.mine], 1);
            only_targets(t, &[b.mine, b.theirs, hawk]);
            t.resolve_all();
            assert_eq!((tapped(t, w), tapped(t, island)), (true, false));
            is(t, b.mine, (2, 2), &[K::Flying]);
            is(t, b.theirs, (3, 3), &[]);
            airborne(t, b.mine, b.theirs, hawk);
            assert_eq!(asked_yes(t, P1), 0);
            over(t, b.mine, (2, 2), &[]);
        }),
        // "Flying. When this creature enters, you get {E}{E}. Whenever this creature attacks,
        // you may pay {E}. If you do, another target attacking creature gains flying until end
        // of turn."
        ("Eddytrail Hawk", |t, n| {
            cr!("603.3d", "107.14", "702.9b", "608.2b");
            let c = enters(t, P0, n, 1);
            assert_eq!(energy(t, P0), 2);
            tempt_p1(t);
            let b = board(t);
            let giant = t.battlefield(P0, "Hill Giant");
            let home = t.battlefield(P0, "Hill Giant");
            let hawk = t.battlefield(P1, "Suntail Hawk");
            someone_else(t, b.mine);
            attack_n(t, &[c], 0);
            my_next(t);
            aim(t, b.mine);
            may(t, false);
            attack_n(t, &[c, b.mine, giant], 1);
            only_targets(t, &[b.mine, giant]);
            t.resolve_all();
            assert_eq!((asked_yes(t, P0), energy(t, P0)), (1, 2));
            is(t, b.mine, (2, 2), &[]);
            my_next(t);
            // Its target is gone: nothing can be paid.
            aim(t, giant);
            may(t, true);
            attack_n(t, &[c, giant], 1);
            vanish(t, giant);
            t.resolve_all();
            ruling!(
                "Eddytrail Hawk",
                "You can't pay any {E} even if you want to."
            );
            assert_eq!((asked_yes(t, P0), energy(t, P0)), (1, 2));
            t.clear_answers();
            my_next(t);
            aim(t, b.mine);
            may(t, true);
            may(t, true);
            attacks(t, &[c, b.mine], 1);
            ruling!(
                "Eddytrail Hawk",
                "You can't pay that amount multiple times to multiply the effect."
            );
            assert_eq!((asked_yes(t, P0), energy(t, P0)), (2, 1));
            t.clear_answers();
            is(t, b.mine, (2, 2), &[K::Flying]);
            is(t, home, (3, 3), &[]);
            airborne(t, b.mine, b.theirs, hawk);
            over(t, b.mine, (2, 2), &[]);
            assert_eq!(energy(t, P0), 1);
            // Without energy.
            t.g.players[0].counters.insert("energy".into(), 0);
            my_next(t);
            aim(t, b.mine);
            may(t, true);
            attacks(t, &[c, b.mine], 1);
            ruling!(
                "Eddytrail Hawk",
                "You can't pay more energy counters than you have."
            );
            is(t, b.mine, (2, 2), &[]);
            assert_eq!(energy(t, P0), 0);
            p1_unasked(t);
        }),
        // "When this creature enters, you get {E}{E}. Whenever this creature attacks, you may
        // pay {E}. If you do, another target attacking creature gains indestructible until end
        // of turn."
        ("Consul's Shieldguard", |t, n| {
            cr!("603.3d", "107.14", "702.12b", "608.2b");
            let c = enters(t, P0, n, 1);
            assert_eq!(energy(t, P0), 2);
            tempt_p1(t);
            let b = board(t);
            let giant = t.battlefield(P0, "Hill Giant");
            let home = t.battlefield(P0, "Hill Giant");
            someone_else(t, b.mine);
            attack_n(t, &[c], 0);
            my_next(t);
            aim(t, b.mine);
            may(t, false);
            attack_n(t, &[c, b.mine, giant], 1);
            only_targets(t, &[b.mine, giant]);
            t.resolve_all();
            assert_eq!((asked_yes(t, P0), energy(t, P0)), (1, 2));
            is(t, b.mine, (2, 2), &[]);
            my_next(t);
            aim(t, giant);
            may(t, true);
            attack_n(t, &[c, giant], 1);
            vanish(t, giant);
            t.resolve_all();
            ruling!(
                "Consul's Shieldguard",
                "You can't pay any {E} even if you want to."
            );
            assert_eq!((asked_yes(t, P0), energy(t, P0)), (1, 2));
            t.clear_answers();
            my_next(t);
            aim(t, b.mine);
            may(t, true);
            may(t, true);
            attacks(t, &[c, b.mine], 1);
            ruling!(
                "Consul's Shieldguard",
                "You can't pay that amount multiple times to multiply the effect."
            );
            assert_eq!((asked_yes(t, P0), energy(t, P0)), (2, 1));
            t.clear_answers();
            is(t, b.mine, (2, 2), &[K::Indestructible]);
            are(t, &[(home, (3, 3)), (c, (3, 4))]);
            fight(t, &[(b.theirs, b.mine)]);
            assert!(t.on_battlefield(b.mine), "3 damage to a 2/2");
            over(t, b.mine, (2, 2), &[]);
            t.g.players[0].counters.insert("energy".into(), 0);
            my_next(t);
            aim(t, b.mine);
            may(t, true);
            attacks(t, &[c, b.mine], 1);
            ruling!(
                "Consul's Shieldguard",
                "You can't pay more energy counters than you have."
            );
            is(t, b.mine, (2, 2), &[]);
            p1_unasked(t);
        }),
        // "When this creature enters, you get {E}{E}. Whenever this creature attacks, you may
        // pay {E}{E}. If you do, it gains first strike until end of turn. Whenever this creature
        // deals combat damage to a player, put a +1/+1 counter on it."
        ("Hexgold Slith", |t, n| {
            cr!("107.14", "702.7b");
            let c = enters(t, P0, n, 1);
            assert_eq!(energy(t, P0), 2);
            tempt_p1(t);
            let b = board(t);
            let bear = t.battlefield(P1, "Grizzly Bears");
            let wall = t.battlefield(P1, "Wall of Stone");
            someone_else(t, b.mine);
            may(t, false);
            attacks(t, &[c], 1);
            assert_eq!((asked_yes(t, P0), energy(t, P0)), (1, 2));
            is(t, c, (2, 1), &[]);
            fight(t, &[(wall, c)]);
            // One {E} isn't enough.
            t.g.players[0].counters.insert("energy".into(), 1);
            my_next(t);
            may(t, true);
            attacks(t, &[c], 1);
            assert_eq!(energy(t, P0), 1);
            is(t, c, (2, 1), &[]);
            t.clear_answers();
            fight(t, &[(wall, c)]);
            t.g.players[0].counters.insert("energy".into(), 3);
            my_next(t);
            may(t, true);
            attacks(t, &[c, b.mine], 1);
            assert_eq!(energy(t, P0), 1);
            is(t, c, (2, 1), &[K::FirstStrike]);
            is(t, b.mine, (2, 2), &[]);
            fight(t, &[(bear, c)]);
            assert!(!t.on_battlefield(bear));
            assert_eq!(damage(t, c), 0, "a 2/1 beats a 2/2");
            over(t, c, (2, 1), &[]);
            p1_unasked(t);
        }),
        // "When this Vehicle enters, you get {E}{E}{E}{E}. Whenever this Vehicle attacks, you
        // may pay {E}{E}. When you do, target instant or sorcery card in your graveyard gains
        // jump-start until end of turn. Crew 1."
        ("Filigree Racer", |t, n| {
            cr!("107.14", "603.12", "603.3d", "702.133a");
            set_life(t, P1, 50);
            let c = enters(t, P0, n, 1);
            assert_eq!(energy(t, P0), 4);
            tempt_p1(t);
            let b = board(t);
            let shock = t.graveyard(P0, "Shock");
            let shock2 = t.graveyard(P0, "Shock");
            let div = t.graveyard(P0, "Divination");
            t.graveyard(P0, "Memnite");
            t.graveyard(P0, "Sol Ring");
            t.graveyard(P1, "Shock");
            someone_else(t, b.mine);
            let ls = [t.battlefield(P0, "Mountain"), t.battlefield(P0, "Island")];
            let fodder = t.hand(P0, "Craw Wurm");
            crew(t, c, &[b.mine]);
            may(t, false);
            attacks(t, &[c], 1);
            assert_eq!((asked_yes(t, P0), energy(t, P0), aimed(t)), (1, 4, 0));
            assert!(!castable(t, P0, shock, JUMP_START));
            my_next(t);
            crew(t, c, &[b.mine]);
            attack_n(t, &[c], 1);
            assert_eq!(aimed(t), 0, "no target yet");
            may(t, true);
            aim(t, shock);
            t.resolve();
            assert_eq!(energy(t, P0), 2);
            stacked(t, 1, "when you do");
            only_targets(t, &[shock, shock2, div]);
            t.resolve_all();
            assert!(castable(t, P0, shock, JUMP_START) && !castable(t, P0, shock2, JUMP_START));
            let (life, hand) = (t.life(P1), t.hand_size(P0));
            t.answer_choose(P0, &[obj(fodder)]);
            ruling!("Filigree Racer", "A spell cast using jump-start will always be exiled afterward, whether it resolves, it's countered, or it leaves the stack in some other way.");
            cast_card_as(t, P0, shock, JUMP_START, &[pl(P1)], 0);
            assert_eq!(ls.map(|l| tapped(t, l)), [true, false], "{{R}}");
            assert_eq!(t.zone(fodder), Zone::Graveyard(P0), "and a card");
            assert_eq!(t.hand_size(P0), hand - 1);
            t.resolve_all();
            assert_eq!((t.life(P1), t.zone(shock)), (life - 2, Zone::Exile));
            // A sorcery, until end of turn; countered, it's exiled too.
            my_next(t);
            t.lands(P0, "Wastes", 1);
            crew(t, c, &[b.mine]);
            may(t, true);
            aim(t, div);
            attacks(t, &[c], 1);
            assert_eq!(energy(t, P0), 0);
            ruling!("Filigree Racer", "you can cast a sorcery using jump-start only when you could normally cast a sorcery.");
            assert!(!castable(t, P0, div, JUMP_START));
            t.advance_to(P0, Step::PostcombatMain);
            assert!(castable(t, P0, div, JUMP_START));
            let s = cast_card_as(t, P0, div, JUMP_START, &[], 0);
            t.g.counter(s, None);
            assert_eq!(t.zone(div), Zone::Exile);
            // Without the energy.
            my_next(t);
            crew(t, c, &[b.mine]);
            may(t, true);
            let k = aimed(t);
            attacks(t, &[c], 1);
            assert_eq!((energy(t, P0), aimed(t)), (0, k));
            t.clear_answers();
            // The duration.
            t.g.players[0].counters.insert("energy".into(), 2);
            my_next(t);
            crew(t, c, &[b.mine]);
            may(t, true);
            aim(t, shock2);
            attacks(t, &[c], 1);
            assert!(castable(t, P0, shock2, JUMP_START));
            my_next(t);
            assert!(!castable(t, P0, shock2, JUMP_START));
            p1_unasked(t);
        }),
    ]);
}

#[test]
fn it_attacks_and_you_may_sacrifice() {
    cr!("508.3a", "118.12", "701.21a", "608.2d", "611.2a", "514.2");
    cases(&[
        // "Whenever this creature attacks, you may sacrifice another creature or artifact. If
        // you do, this creature gains flying until end of turn."
        ("Kill-Zone Acrobat", |t, n| {
            cr!("702.9b");
            let c = t.battlefield(P0, n);
            t.battlefield(P0, "Forest");
            t.battlefield(P0, "Rule of Law");
            let giant = t.battlefield(P1, "Hill Giant");
            let hawk = t.battlefield(P1, "Suntail Hawk");
            t.battlefield(P1, "Sol Ring");
            // Nothing to sacrifice.
            may(t, true);
            attacks(t, &[c], 1);
            is(t, c, (3, 2), &[]);
            assert!(t.on_battlefield(c));
            t.clear_answers();
            my_next(t);
            let mine = t.battlefield(P0, "Grizzly Bears");
            let ring = t.battlefield(P0, "Sol Ring");
            someone_else(t, mine);
            let q = asked_yes(t, P0);
            may_sac(t, None);
            attacks(t, &[c], 1);
            assert_eq!(asked_yes(t, P0), q + 1);
            is(t, c, (3, 2), &[]);
            assert!(t.on_battlefield(mine) && t.on_battlefield(ring));
            my_next(t);
            may_sac(t, Some(ring));
            attacks(t, &[c], 1);
            assert!(exactly(&last_offered(t), &[obj(mine), obj(ring)]));
            assert!(t.on_battlefield(mine) && !t.on_battlefield(ring));
            is(t, c, (3, 2), &[K::Flying]);
            airborne(t, c, giant, hawk);
            over(t, c, (3, 2), &[]);
            my_next(t);
            let other = t.battlefield(P0, "Hill Giant");
            may_sac(t, Some(mine));
            attacks(t, &[c, other], 1);
            assert!(t.in_graveyard(P0, "Grizzly Bears"));
            is(t, c, (3, 2), &[K::Flying]);
            is(t, other, (3, 3), &[]);
        }),
        // "Ward—Pay 3 life. Whenever The Meep attacks, you may sacrifice another creature. If
        // you do, creatures you control have base power and toughness X/X until end of turn,
        // where X is the sacrificed creature's mana value."
        ("The Meep", |t, n| {
            cr!("202.3", "608.2h", "611.2c", "613.4b", "613.4c");
            let c = t.battlefield(P0, n);
            let b = board(t);
            let ox = t.battlefield(P0, "Pillarfield Ox");
            let skiff = t.battlefield(P0, "Sky Skiff");
            someone_else(t, b.mine);
            may_sac(t, None);
            attacks(t, &[c], 1);
            assert_eq!(asked_yes(t, P0), 1);
            are(t, &[(c, (0, 4)), (b.mine, (2, 2)), (ox, (2, 4))]);
            my_next(t);
            with_p1p1_on(t, b.mine, 1);
            let wurm = t.battlefield(P0, "Craw Wurm");
            may_sac(t, Some(wurm));
            attacks(t, &[c, b.mine], 1);
            assert!(exactly(
                &last_offered(t),
                &[obj(b.mine), obj(ox), obj(wurm)]
            ));
            assert!(t.in_graveyard(P0, "Craw Wurm"));
            let late = t.battlefield(P0, "Savannah Lions");
            are(t, &[(c, (6, 6)), (b.mine, (7, 7)), (ox, (6, 6))]);
            are(t, &[(b.theirs, (3, 3)), (late, (2, 1))]);
            // (Crew 1. The Vehicle wasn't a creature as the ability resolved.)
            crew(t, skiff, &[late]);
            assert_eq!(t.pt(skiff), (2, 3));
            let life = t.life(P1);
            end_combat(t);
            assert_eq!(t.life(P1), life - 13);
            over(t, c, (0, 4), &[]);
            are(t, &[(b.mine, (3, 3)), (ox, (2, 4))]);
            // The mana value, not the power or toughness: a 2/4 for {3}{W}, then a {0} Memnite
            // leaves only the creature with a counter.
            my_next(t);
            may_sac(t, Some(ox));
            attacks(t, &[c], 1);
            are(t, &[(c, (4, 4)), (b.mine, (5, 5)), (late, (4, 4))]);
            my_next(t);
            let m = t.battlefield(P0, "Memnite");
            may_sac(t, Some(m));
            attacks(t, &[c], 1);
            is(t, b.mine, (1, 1), &[]);
            assert!(!t.on_battlefield(c) && !t.on_battlefield(late));
        }),
        // "Flying. Whenever this creature attacks, you may sacrifice another creature. If you
        // do, this creature gains double strike until end of turn."
        ("Ragefire Hellkite", |t, n| {
            cr!("702.4b");
            set_life(t, P1, 50);
            let c = t.battlefield(P0, n);
            t.battlefield(P0, "Sol Ring");
            t.battlefield(P1, "Hill Giant");
            // No other creature.
            may(t, true);
            attacks(t, &[c], 1);
            is(t, c, (5, 3), &[K::Flying]);
            t.clear_answers();
            my_next(t);
            let mine = t.battlefield(P0, "Grizzly Bears");
            let ox = t.battlefield(P0, "Pillarfield Ox");
            someone_else(t, mine);
            let q = asked_yes(t, P0);
            may_sac(t, None);
            attacks(t, &[c], 1);
            assert_eq!(asked_yes(t, P0), q + 1);
            is(t, c, (5, 3), &[K::Flying]);
            my_next(t);
            let life = t.life(P1);
            may_sac(t, Some(ox));
            attacks(t, &[c, mine], 1);
            assert!(exactly(&last_offered(t), &[obj(mine), obj(ox)]));
            assert!(t.in_graveyard(P0, "Pillarfield Ox"));
            is(t, c, (5, 3), &[K::Flying, K::DoubleStrike]);
            is(t, mine, (2, 2), &[]);
            end_combat(t);
            assert_eq!(t.life(P1), life - 12);
            over(t, c, (5, 3), &[K::Flying]);
        }),
        // "Flying. At the beginning of your end step, create a Blood token for each player who
        // lost life this turn. Whenever Strefan attacks, you may sacrifice two Blood tokens. If
        // you do, you may put a Vampire card from your hand onto the battlefield tapped and
        // attacking. It gains indestructible until end of turn."
        ("Strefan, Maurer Progenitor", |t, n| {
            cr!("508.4", "702.12b", "111.10g");
            *t = TestGame::new(3);
            let c = t.battlefield(P0, n);
            let b = board(t);
            t.hand(P0, "Memnite");
            let v = t.hand(P0, "Barony Vampire");
            let v2 = t.hand(P0, "Vampire Noble");
            t.hand(P1, "Vampire Noble");
            // P0 loses 2 life and gains 3; P1 loses life.
            casts(t, P0, "Shock", &[pl(P0)], 0);
            casts(t, P0, "Healing Salve", &[pl(P0)], 0);
            assert_eq!(t.life(P0), 21);
            attack_as(t, &[(b.mine, pl(P1))], 0);
            end_combat(t);
            trigger_at(t, P0, Step::End, 1);
            t.resolve_all();
            ruling!("Strefan, Maurer Progenitor", "Strefan's first triggered ability counts the number of players that lost any amount of life, even if they also gained that much or more life this turn.");
            let two = assert_tokens(t, P0, 2, "Blood", None, &[], CardType::Artifact);
            // Declined; P1 loses life again: three.
            my_next(t);
            may(t, false);
            attack_as(t, &[(c, pl(P1))], 1);
            t.resolve_all();
            assert_eq!((asked_yes(t, P0), all_tokens(t, P0).len()), (1, 2));
            end_combat(t);
            assert_eq!(t.life(P1), 15);
            at(t, P0, Step::End);
            let ts = all_tokens(t, P0);
            assert_eq!(ts.len(), 3);
            // Sacrificed for a Vampire card, which attacks P2. (Neither P1's Blood tokens nor
            // P0's other token and its artifact that's a copy of a Blood token.)
            my_next(t);
            let p1s = [0; 2].map(|_| {
                enters(t, P1, "Blood Fountain", 1);
                *all_tokens(t, P1).last().unwrap()
            });
            cast_resolve(t, P0, "Strike It Rich", &[]);
            let mut new = all_tokens(t, P0).into_iter().filter(|x| !ts.contains(x));
            let treasure = new.next().unwrap();
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[obj(two[0])]);
            let steel = enters(t, P0, "Sculpting Steel", 0);
            assert!(t.obj_now(steel).chars.has_subtype("Blood"));
            t.clear_answers();
            may(t, true);
            t.answer_choose(P0, &[obj(two[0]), obj(ts[2])]);
            may(t, true);
            t.answer_choose(P0, &[obj(v)]);
            attack_as(t, &[(c, pl(P1)), (b.mine, pl(P1))], 1);
            t.answer_choose(P0, &[pl(P2)]);
            t.resolve_all();
            assert!([p1s[0], p1s[1], treasure, steel]
                .iter()
                .all(|x| t.on_battlefield(*x)));
            vanish(t, treasure);
            vanish(t, steel);
            assert_eq!(all_tokens(t, P0), [two[1]]);
            let offers: Vec<Vec<Entity>> = t
                .asked()
                .into_iter()
                .filter_map(|(_, d)| match d {
                    Decision::ChooseEntities { candidates, .. } => Some(candidates),
                    _ => None,
                })
                .collect();
            let three: Vec<Entity> = ts.iter().map(|x| obj(*x)).collect();
            assert!(
                offers.iter().any(|o| exactly(o, &three)),
                "Blood tokens: {offers:?}"
            );
            assert!(
                offers.iter().any(|o| exactly(o, &[obj(v), obj(v2)])),
                "Vampire cards: {offers:?}"
            );
            let v = t.g.current(v);
            assert!(t.on_battlefield(v) && tapped(t, v) && t.g.is_attacking(v));
            is(t, v, (3, 2), &[K::Indestructible]);
            is(t, c, (3, 2), &[K::Flying]);
            cant_be_destroyed(t, v);
            end_combat(t);
            assert_eq!([t.life(P1), t.life(P2)], [15 - 5, 20 - 3]);
            over(t, v, (3, 2), &[]);
            t.g.destroy(v, None);
            assert!(!t.on_battlefield(v), "until end of turn");
            // Two were created at that end step (P1 and P2 lost life): three again. This time P0
            // keeps the other Vampire card.
            my_next(t);
            assert_eq!(all_tokens(t, P0).len(), 3);
            let hand = t.hand_size(P0);
            may(t, true);
            may(t, false);
            attack_as(t, &[(c, pl(P1))], 1);
            t.resolve_all();
            assert_eq!((all_tokens(t, P0).len(), t.hand_size(P0)), (1, hand));
            // One Blood token isn't enough.
            t.advance_to(P0, Step::DeclareBlockers);
            my_next(t);
            let ts = all_tokens(t, P0);
            for x in &ts[1..] {
                vanish(t, *x);
            }
            t.clear_answers();
            may(t, true);
            attack_as(t, &[(c, pl(P1))], 1);
            t.resolve_all();
            assert_eq!((all_tokens(t, P0).len(), t.hand_size(P0)), (1, hand + 1));
        }),
    ]);
}

// "You may sacrifice two [things]. If you do, ...": a cost (CR 118.12) that can't be paid in
// part (CR 118.3): with only one, nothing is sacrificed and nothing follows. (Strefan, above,
// was given its Vampire for one Blood token.)
#[test]
fn you_may_sacrifice_two_isnt_done_with_one() {
    cr!("118.3", "118.12", "608.2d");
    cases(&[
        // "You may sacrifice two Foods. If you do, create a 7/7 green Giant creature token.
        // Otherwise, create three Food tokens."
        ("Giant Opportunity", |t, n| {
            t.battlefield(P0, "Sol Ring");
            t.battlefield(P1, "Golden Egg");
            // None.
            may(t, true);
            casts(t, P0, n, &[], 0);
            t.clear_answers();
            for f in assert_tokens(t, P0, 3, "Food", None, &[], CardType::Artifact) {
                vanish(t, f);
            }
            // One.
            let food = t.battlefield(P0, "Golden Egg");
            may(t, true);
            casts(t, P0, n, &[], 0);
            t.clear_answers();
            assert!(t.on_battlefield(food));
            assert_eq!(asked_yes(t, P0), 0);
            let foods = assert_tokens(t, P0, 3, "Food", None, &[], CardType::Artifact);
            use_predefined(t, foods[1]);
            may(t, true);
            t.answer_choose(P0, &[obj(food), obj(foods[0])]);
            casts(t, P0, n, &[], 0);
            assert!(!t.on_battlefield(food) && !t.on_battlefield(foods[0]));
            assert!(t.on_battlefield(foods[1]) && t.on_battlefield(foods[2]));
            let ts = all_tokens(t, P0);
            assert_eq!(ts.len(), 3, "and no more Foods");
            let giant = ts.into_iter().find(|x| !foods.contains(x)).unwrap();
            assert!(has_types(t, giant, &[CardType::Creature], &["Giant"]));
            is(t, giant, (7, 7), &[]);
            assert!(!tapped(t, giant));
            let green: Vec<Color> = t.obj_now(giant).chars.colors.iter().collect();
            assert_eq!(green, [Color::Green]);
            assert_eq!([P0, P1].map(|p| asked_yes(t, p)), [1, 0]);
        }),
        // "This creature enters tapped and doesn't untap during your untap step. At the
        // beginning of your upkeep, you may sacrifice two Islands. If you do, untap this
        // creature."
        ("Leviathan", |t, n| {
            let c = t.battlefield(P0, n);
            tap(t, c);
            let i = t.battlefield(P0, "Island");
            t.battlefield(P0, "Forest");
            t.battlefield(P1, "Island");
            may(t, true);
            trigger_at(t, P0, Step::Upkeep, 1);
            t.resolve_all();
            t.clear_answers();
            assert!(t.on_battlefield(i) && tapped(t, c));
            trigger_at(t, P1, Step::Upkeep, 0);
            let i2 = t.battlefield(P0, "Island");
            may(t, true);
            trigger_at(t, P0, Step::Upkeep, 1);
            t.resolve_all();
            assert!(!t.on_battlefield(i) && !t.on_battlefield(i2) && !tapped(t, c));
            assert_eq!([P0, P1].map(|p| asked_yes(t, p)), [1, 0]);
        }),
        // "At the beginning of your end step, target opponent may sacrifice two nonland,
        // nontoken permanents of their choice. If they don't, you draw two cards."
        ("Rakdos, Patron of Chaos", |t, n| {
            cr!("701.21a");
            t.battlefield(P0, n);
            t.battlefield(P0, "Sol Ring");
            // One such permanent, a land and two tokens.
            let ring = t.battlefield(P1, "Sol Ring");
            t.battlefield(P1, "Forest");
            soldiers(t, P1);
            // An end step of P0's, P1 answering `yes`: how many times P1 was asked, and how
            // many cards P0 drew.
            let end = |t: &mut TestGame, yes: bool| {
                let (q, h) = (asked_yes(t, P1), t.hand_size(P0));
                t.answer_yes(P1, yes);
                trigger_at(t, P0, Step::End, 1);
                t.resolve_all();
                t.clear_answers();
                jump(t, P0);
                (asked_yes(t, P1) - q, t.hand_size(P0) - h)
            };
            assert_eq!(end(t, true), (0, 2));
            assert!(t.on_battlefield(ring));
            // "Equipped creature ... can't be sacrificed": the Equipment is the only one.
            vanish(t, ring);
            let bear = t.battlefield(P1, "Grizzly Bears");
            let suit = t.battlefield(P1, "Assault Suit");
            attach(t, suit, bear);
            assert_eq!(end(t, true), (0, 2));
            assert!(t.on_battlefield(suit));
            // Two: declined, then sacrificed.
            let ring = t.battlefield(P1, "Sol Ring");
            assert_eq!(end(t, false), (1, 2));
            assert!(t.on_battlefield(suit) && t.on_battlefield(ring));
            assert_eq!(end(t, true), (1, 0));
            assert!(!t.on_battlefield(suit) && !t.on_battlefield(ring));
            assert!(t.on_battlefield(bear));
            assert_eq!(all_tokens(t, P1).len(), 2);
            trigger_at(t, P1, Step::End, 0);
        }),
        // "At the beginning of your end step, you may sacrifice three other nonland
        // permanents. If you do, return a creature card from your graveyard to the
        // battlefield with a finality counter on it." (Level 3.)
        ("Scavenger's Talent", |t, n| {
            let c = t.battlefield(P0, n);
            t.g.obj_mut(c).class_level = 3;
            t.g.recompute();
            let b = board(t);
            t.battlefield(P0, "Forest");
            let wurm = t.graveyard(P0, "Craw Wurm");
            // Two others.
            may(t, true);
            trigger_at(t, P0, Step::End, 1);
            t.resolve_all();
            t.clear_answers();
            assert!(t.on_battlefield(b.mine) && t.on_battlefield(b.ring));
            assert_eq!(t.zone(wurm), Zone::Graveyard(P0));
            // Three.
            jump(t, P0);
            let m = t.battlefield(P0, "Memnite");
            may(t, true);
            t.answer_choose(P0, &[obj(b.mine), obj(b.ring), obj(m)]);
            t.answer_choose(P0, &[obj(wurm)]);
            trigger_at(t, P0, Step::End, 1);
            t.resolve_all();
            assert!([b.mine, b.ring, m].iter().all(|x| !t.on_battlefield(*x)));
            let w = t.g.current(wurm);
            assert!(t.on_battlefield(w) && t.on_battlefield(c));
            assert_eq!(t.counters(w, "finality"), 1);
        }),
        // "When this creature enters, any player may sacrifice two creatures of their choice.
        // If a player does, sacrifice this creature."
        ("Prowling Pangolin", |t, n| {
            interp!("any-player-may-after-a-payment");
            t.battlefield(P0, "Sol Ring");
            t.battlefield(P1, "Sol Ring");
            let bear = t.battlefield(P1, "Grizzly Bears");
            // Each player, answering `yes`: how many times they were asked.
            let enter = |t: &mut TestGame, yes: [bool; 2]| {
                let before = [asked_yes(t, P0), asked_yes(t, P1)];
                t.answer_yes(P0, yes[0]);
                t.answer_yes(P1, yes[1]);
                let c = enters(t, P0, n, 1);
                t.clear_answers();
                (
                    c,
                    asked_yes(t, P0) - before[0],
                    asked_yes(t, P1) - before[1],
                )
            };
            // One creature each: P0's is the Pangolin.
            let (c, q0, q1) = enter(t, [true, true]);
            assert_eq!((q0, q1), (0, 0));
            assert!(t.on_battlefield(c) && t.on_battlefield(bear));
            // Two each: P0 declines, P1 doesn't.
            let m = t.battlefield(P1, "Memnite");
            let (d, q0, q1) = enter(t, [false, true]);
            assert_eq!((q0, q1), (1, 1));
            assert!(!t.on_battlefield(d) && !t.on_battlefield(bear) && !t.on_battlefield(m));
            assert!(t.on_battlefield(c));
            // P0 sacrifices the two Pangolins; P1, with two again, is asked as well.
            t.battlefield(P1, "Memnite");
            t.battlefield(P1, "Memnite");
            let (d, q0, q1) = enter(t, [true, false]);
            assert_eq!((q0, q1), (1, 1));
            assert!(!t.on_battlefield(d) && !t.on_battlefield(c));
            // Both decline.
            t.battlefield(P0, "Memnite");
            let (d, q0, q1) = enter(t, [false, false]);
            assert_eq!((q0, q1), (1, 1));
            assert!(t.on_battlefield(d));
        }),
        // "At the beginning of each upkeep, any player may sacrifice two lands of their choice
        // or have this enchantment deal 5 damage to that player. If a player does either,
        // destroy this enchantment."
        ("Worms of the Earth", |t, n| {
            interp!("any-player-may-after-a-payment");
            let c = t.battlefield(P0, n);
            let own = t.battlefield(P0, "Forest");
            let l = t.battlefield(P1, "Forest");
            t.battlefield(P1, "Sol Ring");
            // Nobody has two lands to sacrifice: the damage is the only choice, declined.
            t.answer_yes(P0, false);
            t.answer_yes(P1, false);
            trigger_at(t, P1, Step::Upkeep, 1);
            t.resolve_all();
            assert_eq!((asked_yes(t, P0), asked_yes(t, P1)), (1, 1));
            assert!(t.on_battlefield(c));
            assert_eq!(lives(t), [20, 20]);
            // P0 takes the damage. Destroyed.
            t.answer_yes(P0, true);
            t.answer_yes(P1, false);
            trigger_at(t, P0, Step::Upkeep, 1);
            t.resolve_all();
            assert!(!t.on_battlefield(c));
            assert_eq!(lives(t), [15, 20]);
            assert_eq!(asked_yes(t, P1), 2, "P1 is asked all the same");
            assert!(t.on_battlefield(own) && t.on_battlefield(l));
            // P1 sacrifices two lands.
            let c = t.battlefield(P0, n);
            let l2 = t.battlefield(P1, "Forest");
            t.answer_yes(P0, false);
            t.answer_yes(P1, true);
            trigger_at(t, P1, Step::Upkeep, 1);
            t.resolve_all();
            assert!(!t.on_battlefield(c));
            assert!(!t.on_battlefield(l) && !t.on_battlefield(l2) && t.on_battlefield(own));
            assert_eq!(lives(t), [15, 20]);
            // P1 takes the damage.
            let c = t.battlefield(P0, n);
            t.answer_yes(P0, false);
            t.answer_yes(P1, true);
            trigger_at(t, P0, Step::Upkeep, 1);
            t.resolve_all();
            assert!(!t.on_battlefield(c) && t.on_battlefield(own));
            assert_eq!(lives(t), [15, 15]);
        }),
    ]);
}
