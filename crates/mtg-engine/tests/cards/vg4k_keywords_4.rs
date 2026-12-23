//! Structure-coverage tests (item `verified-gap-4`): abilities that trigger when a creature
//! attacks and grant a keyword (or base power and toughness, or flashback) to a target. Each
//! case checks that another creature's attack doesn't trigger the ability, exactly which
//! targets were offered, that only the target is affected, what the keyword does in combat,
//! and that it's gone the next turn.

use super::vg4k_common::*;

const FLASHBACK: CastMethod = CastMethod::Keyword(K::Flashback);

/// P0 attacks P1 with `attackers`; one ability triggers, offers exactly `offered` as targets
/// (one of them) and gives `to` the keyword `k` (one instance of it), and nothing to the
/// others. Stays in the declare attackers step.
#[track_caller]
fn lends(t: &mut TestGame, attackers: &[ObjectId], to: ObjectId, offered: &[ObjectId], k: K) {
    lends_of(t, (1, 1), attackers, to, offered, k);
}

/// As [`lends`], for a choice of `count.0` to `count.1` targets.
#[track_caller]
fn lends_of(
    t: &mut TestGame,
    count: (u32, u32),
    attackers: &[ObjectId],
    to: ObjectId,
    offered: &[ObjectId],
    k: K,
) {
    let n: Vec<usize> = offered.iter().map(|x| instances(t, *x, k)).collect();
    aim(t, to);
    attack_n(t, attackers, 1);
    only_targets_of(t, count, offered);
    t.resolve_all();
    for (x, n) in offered.iter().zip(n) {
        let want = n + usize::from(*x == to);
        let name = t.obj_now(*x).chars.name.clone();
        assert_eq!(instances(t, *x, k), want, "{name}'s instances of {k:?}");
    }
    assert!(kw(t, to, k));
}

/// P0's `other` attacks alone, and nothing triggers; then it's P0's next turn.
fn someone_else(t: &mut TestGame, other: ObjectId) {
    attack_n(t, &[other], 0);
    my_next(t);
}

#[test]
fn it_attacks_and_another_target_gains_a_keyword() {
    cr!("508.3a", "603.3d", "115.1d", "611.2a", "514.2");
    cases(&[
        // "Deathtouch. Whenever this creature attacks, another target Assassin you control gains
        // deathtouch until end of turn."
        ("Poison-Blade Mentor", |t, n| {
            cr!("702.2b");
            let c = t.battlefield(P0, n);
            let b = board(t);
            t.battlefield(P1, "Silent Assassin");
            let wurm = t.battlefield(P1, "Craw Wurm");
            // No other Assassin of P0's.
            attack_n(t, &[c], 0);
            my_next(t);
            let a = t.battlefield(P0, "Silent Assassin");
            let a2 = t.battlefield(P0, "Merfolk Assassin");
            someone_else(t, a);
            lends(t, &[c, a, b.mine], a, &[a, a2], K::Deathtouch);
            is(t, b.mine, (2, 2), &[]);
            fight(t, &[(wurm, a)]);
            assert!(!t.on_battlefield(wurm), "2 damage to a 6/4");
            my_next(t);
            lends(t, &[c], a2, &[a2], K::Deathtouch);
            over(t, a2, (1, 2), &[]);
        }),
        // "Flying. Whenever this creature attacks, another target Dinosaur you control gains
        // flying until end of turn."
        ("Majestic Heliopterus", |t, n| {
            cr!("702.9b");
            let c = t.battlefield(P0, n);
            let b = board(t);
            t.battlefield(P1, "Frenzied Raptor");
            let hawk = t.battlefield(P1, "Suntail Hawk");
            attack_n(t, &[c], 0);
            my_next(t);
            let d = t.battlefield(P0, "Raptor Companion");
            let d2 = t.battlefield(P0, "Orazca Raptor");
            someone_else(t, d);
            lends(t, &[c, d, b.mine], d, &[d, d2], K::Flying);
            airborne(t, d, b.theirs, hawk);
            assert!(legal_block(t, &[(b.theirs, b.mine)]));
            over(t, d, (3, 1), &[]);
        }),
        // "Deathtouch. Wintermoor Commander's toughness is equal to the number of Knights you
        // control. Whenever this creature attacks, another target Knight you control gains
        // indestructible until end of turn."
        ("Wintermoor Commander", |t, n| {
            cr!("702.12b", "613.4a", "704.5g");
            let c = t.battlefield(P0, n);
            let b = board(t);
            t.battlefield(P1, "Knight Errant");
            ruling!(
                "Wintermoor Commander",
                "its ability will count itself, so it'll be at least 2/1."
            );
            is(t, c, (2, 1), &[K::Deathtouch]);
            attack_n(t, &[c], 0);
            my_next(t);
            let k = t.battlefield(P0, "Knight Errant");
            let k2 = t.battlefield(P0, "Trokin High Guard");
            is(t, c, (2, 3), &[K::Deathtouch]);
            someone_else(t, k);
            lends(t, &[c, b.mine], k, &[k, k2], K::Indestructible);
            cant_be_destroyed(t, k);
            hits(t, b.theirs, obj(c), 2);
            assert!(t.on_battlefield(c));
            ruling!("Wintermoor Commander", "nonlethal damage dealt to Wintermoor Commander may become lethal if Knights you control leave the battlefield during that turn.");
            moves(t, k2, Zone::Exile);
            assert!(!t.on_battlefield(c), "a 2/2 with 2 damage");
            over(t, k, (2, 2), &[]);
            t.g.destroy(k, None);
            assert!(!t.on_battlefield(k), "until end of turn");
        }),
        // "Whenever this creature attacks, another target attacking Knight gains menace until
        // end of turn."
        ("Ogre Errant", |t, n| {
            cr!("702.111b");
            let c = t.battlefield(P0, n);
            let b = board(t);
            let k = t.battlefield(P0, "Knight Errant");
            let k2 = t.battlefield(P0, "Trokin High Guard");
            let home = t.battlefield(P0, "Knight of New Benalia");
            let m = t.battlefield(P1, "Memnite");
            // Not attacking.
            attack_n(t, &[c, b.mine], 0);
            my_next(t);
            someone_else(t, k);
            lends(t, &[c, b.mine, k, k2], k, &[k, k2], K::Menace);
            is(t, home, (3, 1), &[]);
            menacing(t, k, b.theirs, m);
            assert!(legal_block(t, &[(m, k2)]));
            over(t, k, (2, 2), &[]);
        }),
        // "Deathtouch. Whenever this creature attacks, another target creature you control gains
        // deathtouch until end of turn."
        ("Flesh Burrower", |t, n| {
            cr!("702.2b");
            let c = t.battlefield(P0, n);
            t.battlefield(P0, "Sol Ring");
            t.battlefield(P1, "Hill Giant");
            let wurm = t.battlefield(P1, "Craw Wurm");
            attack_n(t, &[c], 0);
            my_next(t);
            let mine = t.battlefield(P0, "Grizzly Bears");
            let ox = t.battlefield(P0, "Pillarfield Ox");
            someone_else(t, mine);
            lends(t, &[c, ox], ox, &[mine, ox], K::Deathtouch);
            fight(t, &[(wurm, ox)]);
            assert!(!t.on_battlefield(wurm), "2 damage to a 6/4");
            my_next(t);
            lends(t, &[c], mine, &[mine], K::Deathtouch);
            over(t, mine, (2, 2), &[]);
        }),
        // "This creature enters with a shield counter on it. Whenever this creature attacks, up
        // to one other target creature gains flying until end of turn."
        ("Wingshield Agent", |t, n| {
            cr!("115.6", "702.9b");
            let c = t.battlefield(P0, n);
            let b = board(t);
            let hawk = t.battlefield(P1, "Suntail Hawk");
            someone_else(t, b.mine);
            let others = [b.mine, b.theirs, hawk];
            lends_of(t, (0, 1), &[c, b.mine], b.mine, &others, K::Flying);
            airborne(t, b.mine, b.theirs, hawk);
            assert!(legal_block(t, &[(b.theirs, c)]));
            over(t, b.mine, (2, 2), &[]);
            my_next(t);
            lends_of(t, (0, 1), &[c], b.theirs, &others, K::Flying);
            my_next(t);
            t.answer_targets(P0, &[]);
            attacks(t, &[c, b.mine], 1);
            are(t, &[(c, (2, 3)), (b.mine, (2, 2)), (b.theirs, (3, 3))]);
        }),
    ]);
}

#[test]
fn it_attacks_and_a_target_you_control_gains_a_keyword() {
    cr!("508.3a", "603.3d", "115.1d", "611.2a", "514.2");
    cases(&[
        // "Flying. Whenever this creature attacks, target Knight you control gains flying until
        // end of turn."
        ("Garrison Griffin", |t, n| {
            cr!("702.9b");
            let c = t.battlefield(P0, n);
            let b = board(t);
            t.battlefield(P1, "Knight Errant");
            let hawk = t.battlefield(P1, "Suntail Hawk");
            attack_n(t, &[c], 0);
            my_next(t);
            let k = t.battlefield(P0, "Knight Errant");
            let k2 = t.battlefield(P0, "Trokin High Guard");
            someone_else(t, k);
            lends(t, &[c, k, b.mine], k, &[k, k2], K::Flying);
            airborne(t, k, b.theirs, hawk);
            assert!(legal_block(t, &[(b.theirs, b.mine)]));
            over(t, k, (2, 2), &[]);
        }),
        // "Flying. Whenever this creature attacks, target creature you control gains flying
        // until end of turn."
        ("Chasm Drake", |t, n| {
            cr!("702.9b");
            let c = t.battlefield(P0, n);
            let b = board(t);
            let giant = t.battlefield(P0, "Hill Giant");
            let hawk = t.battlefield(P1, "Suntail Hawk");
            someone_else(t, b.mine);
            lends(
                t,
                &[c, b.mine, giant],
                b.mine,
                &[c, b.mine, giant],
                K::Flying,
            );
            airborne(t, b.mine, b.theirs, hawk);
            assert!(legal_block(t, &[(b.theirs, giant)]));
            over(t, b.mine, (2, 2), &[]);
        }),
        // "Deathtouch. Whenever this creature attacks, target legendary creature you control
        // gains deathtouch until end of turn."
        ("Mirkwood Spider", |t, n| {
            cr!("205.4a", "702.2b");
            let c = t.battlefield(P0, n);
            let b = board(t);
            // Legendary, but no creature; P1's legendary creature.
            t.battlefield(P0, "Krark's Thumb");
            t.battlefield(P1, "Isamaru, Hound of Konda");
            let wurm = t.battlefield(P1, "Craw Wurm");
            attack_n(t, &[c], 0);
            my_next(t);
            let l = t.battlefield(P0, "Isamaru, Hound of Konda");
            let l2 = t.battlefield(P0, "Kasimir the Lone Wolf");
            someone_else(t, l2);
            lends(t, &[c, l, b.mine], l, &[l, l2], K::Deathtouch);
            is(t, b.mine, (2, 2), &[]);
            fight(t, &[(wurm, l)]);
            assert!(!t.on_battlefield(wurm), "2 damage to a 6/4");
            my_next(t);
            lends(t, &[c], l2, &[l2], K::Deathtouch);
            over(t, l2, (5, 3), &[]);
        }),
        // "This creature enters with a shield counter on it. Whenever this creature attacks,
        // target creature you control has base power and toughness 4/4 until end of turn."
        ("Voice of the Vermin", |t, n| {
            cr!("613.4b", "613.4c");
            let c = t.battlefield(P0, n);
            let b = board(t);
            let wurm = t.battlefield(P0, "Craw Wurm");
            someone_else(t, b.mine);
            with_p1p1_on(t, b.mine, 1);
            aim(t, b.mine);
            attack_n(t, &[c, b.mine], 1);
            only_targets(t, &[c, b.mine, wurm]);
            t.resolve_all();
            are(t, &[(b.mine, (5, 5)), (c, (2, 2)), (wurm, (6, 4))]);
            let life = t.life(P1);
            end_combat(t);
            assert_eq!(t.life(P1), life - 7);
            over(t, b.mine, (3, 3), &[]);
            my_next(t);
            aim(t, wurm);
            attacks(t, &[c], 1);
            are(t, &[(wurm, (4, 4)), (b.mine, (3, 3))]);
            over(t, wurm, (6, 4), &[]);
        }),
    ]);
}

#[test]
fn it_attacks_and_a_target_creature_gains_a_keyword() {
    cr!("508.3a", "603.3d", "115.1d", "611.2a", "514.2");
    cases(&[
        // "Whenever Nori attacks, target attacking creature gains first strike until end of
        // turn."
        ("Nori, Teller of Tales", |t, n| {
            cr!("702.7b");
            let c = t.battlefield(P0, n);
            let b = board(t);
            let home = t.battlefield(P0, "Hill Giant");
            let bear = t.battlefield(P1, "Grizzly Bears");
            someone_else(t, b.mine);
            lends(t, &[c, b.mine], b.mine, &[c, b.mine], K::FirstStrike);
            are(t, &[(home, (3, 3)), (b.theirs, (3, 3))]);
            fight(t, &[(bear, b.mine)]);
            assert!(!t.on_battlefield(bear));
            assert_eq!(damage(t, b.mine), 0);
            over(t, b.mine, (2, 2), &[]);
            my_next(t);
            lends(t, &[c], c, &[c], K::FirstStrike);
        }),
        // "Flying. Whenever Gwaihir attacks, target attacking creature gains flying until end of
        // turn. At the beginning of each end step, if you gained 3 or more life this turn, create
        // a 3/3 white Bird creature token with flying and "Whenever this token attacks, target
        // attacking creature gains flying until end of turn.""
        ("Gwaihir, Greatest of the Eagles", |t, n| {
            cr!("702.9b");
            set_life(t, P1, 50);
            let c = t.battlefield(P0, n);
            let b = board(t);
            let giant = t.battlefield(P0, "Hill Giant");
            let home = t.battlefield(P0, "Hill Giant");
            let hawk = t.battlefield(P1, "Suntail Hawk");
            someone_else(t, b.mine);
            lends(
                t,
                &[c, b.mine, giant],
                b.mine,
                &[c, b.mine, giant],
                K::Flying,
            );
            is(t, home, (3, 3), &[]);
            airborne(t, b.mine, b.theirs, hawk);
            assert!(legal_block(t, &[(b.theirs, giant)]));
            over(t, b.mine, (2, 2), &[]);
            // Not after gaining 2 life; after gaining 3, at the end step of P1's turn.
            my_next(t);
            t.g.gain_life(P0, 2);
            trigger_at(t, P0, Step::End, 0);
            next_main(t, P1);
            t.g.gain_life(P0, 3);
            trigger_at(t, P1, Step::End, 1);
            t.resolve_all();
            let bird = assert_tokens(
                t,
                P0,
                1,
                "Bird",
                Some((3, 3)),
                &[Color::White],
                CardType::Creature,
            )[0];
            is(t, bird, (3, 3), &[K::Flying]);
            assert!(!tapped(t, bird));
            my_next(t);
            let all = [bird, b.mine, giant];
            lends(t, &all, giant, &all, K::Flying);
            over(t, giant, (3, 3), &[]);
            // After gaining 7, at the end step of P0's: one Bird more.
            my_next(t);
            t.g.gain_life(P0, 7);
            trigger_at(t, P0, Step::End, 1);
            t.resolve_all();
            assert_eq!(all_tokens(t, P0).len(), 2);
        }),
        // "Whenever this creature attacks, target attacking creature gains trample until end of
        // turn."
        ("Malamet Brawler", |t, n| {
            cr!("702.19b");
            let c = t.battlefield(P0, n);
            let b = board(t);
            let wurm = t.battlefield(P0, "Craw Wurm");
            let home = t.battlefield(P0, "Hill Giant");
            someone_else(t, b.mine);
            lends(t, &[c, wurm], wurm, &[c, wurm], K::Trample);
            is(t, home, (3, 3), &[]);
            assert_eq!(
                trampled(t, wurm, b.theirs, 3),
                2 + 3,
                "the Brawler's 2 and 3 of 6"
            );
            over(t, wurm, (6, 4), &[]);
            my_next(t);
            lends(t, &[c], c, &[c], K::Trample);
        }),
        // "Flying. Whenever this creature attacks, you may have target creature gain flying
        // until end of turn."
        ("Kinsbaile Balloonist", |t, n| {
            cr!("702.9b", "608.2d");
            let c = t.battlefield(P0, n);
            let b = board(t);
            let hawk = t.battlefield(P1, "Suntail Hawk");
            someone_else(t, b.mine);
            may(t, true);
            lends(
                t,
                &[c, b.mine],
                b.mine,
                &[c, b.mine, b.theirs, hawk],
                K::Flying,
            );
            assert_eq!(asked_yes(t, P0), 1);
            airborne(t, b.mine, b.theirs, hawk);
            over(t, b.mine, (2, 2), &[]);
            my_next(t);
            aim(t, b.mine);
            may(t, false);
            attacks(t, &[c, b.mine], 1);
            assert_eq!(asked_yes(t, P0), 2);
            is(t, b.mine, (2, 2), &[]);
            assert!(legal_block(t, &[(b.theirs, b.mine)]));
            my_next(t);
            may(t, true);
            lends(t, &[c], b.theirs, &[c, b.mine, b.theirs, hawk], K::Flying);
        }),
        // "Flash. Flying. Whenever this creature attacks, target instant or sorcery card in your
        // graveyard gains flashback until end of turn. The flashback cost is equal to that
        // card's mana cost."
        ("Sphinx of Forgotten Lore", |t, n| {
            cr!("702.34a", "115.1d");
            let c = t.battlefield(P0, n);
            let b = board(t);
            t.graveyard(P0, "Memnite");
            t.graveyard(P0, "Sol Ring");
            t.graveyard(P1, "Shock");
            attack_n(t, &[c], 0);
            my_next(t);
            let shock = t.graveyard(P0, "Shock");
            let shock2 = t.graveyard(P0, "Shock");
            let div = t.graveyard(P0, "Divination");
            someone_else(t, b.mine);
            let ls = [t.battlefield(P0, "Mountain"), t.battlefield(P0, "Island")];
            assert!(!castable(t, P0, shock, FLASHBACK));
            aim(t, shock);
            attack_n(t, &[c], 1);
            only_targets(t, &[shock, shock2, div]);
            t.resolve_all();
            assert!(!castable(t, P0, shock2, FLASHBACK));
            assert!(!castable(t, P0, shock, CastMethod::Normal));
            let life = t.life(P1);
            ruling!("Sphinx of Forgotten Lore", "You can cast a spell using flashback even if it was somehow put into your graveyard without having been cast.");
            let s = cast_card_as(t, P0, shock, FLASHBACK, &[pl(P1)], 0);
            assert_eq!(ls.map(|l| tapped(t, l)), [true, false], "{{R}}");
            t.resolve_all();
            assert_eq!(t.life(P1), life - 2);
            assert_eq!(t.zone(s), Zone::Exile);
            // Until end of turn.
            my_next(t);
            aim(t, shock2);
            attacks(t, &[c], 1);
            assert!(castable(t, P0, shock2, FLASHBACK));
            my_next(t);
            assert!(!castable(t, P0, shock2, FLASHBACK));
            // A sorcery: in the main phase, for {2}{U}; countered, it's exiled too.
            t.lands(P0, "Wastes", 1);
            aim(t, div);
            attacks(t, &[c], 1);
            ruling!("Sphinx of Forgotten Lore", "you can cast a sorcery using flashback only when you could normally cast a sorcery.");
            assert!(!castable(t, P0, div, FLASHBACK));
            t.advance_to(P0, Step::PostcombatMain);
            assert!(castable(t, P0, div, FLASHBACK));
            t.g.objects[ls[1].0 as usize].tapped = true;
            assert!(!castable(t, P0, div, FLASHBACK), "{{U}} is needed");
            untap(t, ls[1]);
            let s = cast_card_as(t, P0, div, FLASHBACK, &[], 0);
            assert_eq!(ls.map(|l| tapped(t, l)), [true, true]);
            t.g.counter(s, None);
            ruling!("Sphinx of Forgotten Lore", "A spell cast using flashback will always be exiled afterward, whether it resolves, is countered, or leaves the stack in some other way.");
            assert_eq!(t.zone(div), Zone::Exile);
        }),
    ]);
}
