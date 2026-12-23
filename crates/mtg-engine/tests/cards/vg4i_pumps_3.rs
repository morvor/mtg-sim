//! Structure-coverage tests (item `verified-gap-4`): abilities that trigger when the creature
//! attacks and change the power and toughness of other creatures (all attackers of a kind, or a
//! target), and exert's "when you do". Each case checks who is affected and by how much, the
//! candidates offered for each target, and that it's over in the next turn.

use super::vg3_common::*;
use super::vg4i_common::*;
use mtg_engine::*;

#[test]
fn pumps_a_group_when_it_attacks() {
    cr!("508.1m", "508.3a", "603.2", "611.2a", "611.2c", "514.2", "613.4c");
    cases(&[
        // "Flanking. Whenever Telim'Tor attacks, all attacking creatures with flanking get +1/+1
        // until end of turn."
        ("Telim'Tor", |t, n| {
            let c = t.battlefield(P0, n);
            let b = board(t);
            let f = t.battlefield(P0, "Benalish Cavalry");
            let home = t.battlefield(P0, "Benalish Cavalry");
            attacks(t, &[c, b.mine, f], 1);
            is(t, c, (3, 3), &[K::Flanking]);
            is(t, f, (3, 3), &[K::Flanking]);
            is(t, home, (2, 2), &[K::Flanking]);
            is(t, b.mine, (2, 2), &[]);
            // They keep it when they don't attack any more.
            end_combat(t);
            is(t, c, (3, 3), &[K::Flanking]);
            is(t, home, (2, 2), &[K::Flanking]);
            over(t, c, (2, 2), &[K::Flanking]);
            is(t, f, (2, 2), &[K::Flanking]);
            my_next(t);
            attack_n(t, &[f], 0);
        }),
        // "Trample, haste. Whenever this creature attacks, attacking creatures get +1/+1 until
        // end of turn. If a Food entered the battlefield under your control this turn, untap
        // those creatures and they get an additional +2/+2 until end of turn."
        ("Motivated Pony", |t, n| {
            cr!("608.2c", "701.26b");
            ruling!(
                "Motivated Pony",
                "If an effect refers to a Food, it means any Food artifact, not just a Food artifact token."
            );
            set_life(t, P1, 60);
            let c = t.battlefield(P0, n);
            let b = board(t);
            let home = t.battlefield(P0, "Hill Giant");
            // Foods that entered in another turn (put there before), or under an opponent's
            // control; another artifact.
            t.battlefield(P0, "Golden Egg");
            enters(t, P1, "Golden Egg", 1);
            enters(t, P0, "Memnite", 0);
            attacks(t, &[c, b.mine], 1);
            is(t, c, (4, 4), &[K::Trample, K::Haste]);
            are(t, &[(b.mine, (3, 3)), (home, (3, 3))]);
            assert!(tapped(t, c) && tapped(t, b.mine));
            over(t, c, (3, 3), &[K::Trample, K::Haste]);
            my_next(t);
            let food = enters(t, P0, "Gingerbrute", 0);
            tap(t, home);
            attack_n(t, &[c, b.mine], 1);
            // It has only to have entered.
            moves(t, food, Zone::Exile);
            t.resolve_all();
            is(t, c, (6, 6), &[K::Trample, K::Haste]);
            are(t, &[(b.mine, (5, 5)), (home, (3, 3))]);
            assert!(!tapped(t, c) && !tapped(t, b.mine) && tapped(t, home));
            over(t, b.mine, (2, 2), &[]);
            // The Food of an earlier turn.
            my_next(t);
            attacks(t, &[c], 1);
            is(t, c, (4, 4), &[K::Trample, K::Haste]);
            my_next(t);
            attack_n(t, &[b.mine], 0);
        }),
        // "Flying, first strike, ward {1}. Whenever Captain America attacks, each other Hero you
        // control gets +X/+X until end of turn, where X is Captain America's toughness."
        ("Captain America, Wings of Freedom", |t, n| {
            cr!("107.1b", "608.2h");
            let c = t.battlefield(P0, n);
            let b = board(t);
            let h1 = t.battlefield(P0, "Luke Cage, Power Man");
            let h2 = t.battlefield(P0, "Black Widow, Intel Expert");
            let theirs = t.battlefield(P1, "Luke Cage, Power Man");
            let (p2, ks2) = (t.pt(h2), [K::FirstStrike]);
            is(t, h2, p2, &ks2);
            attack_n(t, &[c, b.mine], 1);
            // X is as the ability resolves; later changes don't matter.
            with_p1p1_on(t, c, 2);
            t.resolve_all();
            is(t, h1, (5, 8), &[]);
            is(t, h2, (p2.0 + 3, p2.1 + 3), &ks2);
            is(t, c, (5, 3), &[K::Flying, K::FirstStrike]);
            is(t, theirs, (2, 5), &[]);
            is(t, b.mine, (2, 2), &[]);
            with_p1p1_on(t, c, 1);
            is(t, h1, (5, 8), &[]);
            over(t, h1, (2, 5), &[]);
            my_next(t);
            attack_n(t, &[b.mine, h2], 0);
            // He dies first, a 1/-1 as he last existed: X is 0.
            my_next(t);
            attack_n(t, &[c, b.mine], 1);
            t.g.add_counters(obj(c), "-1/-1", 5, None);
            t.settle();
            assert!(!t.on_battlefield(c));
            t.resolve_all();
            is(t, h1, (2, 5), &[]);
            is(t, h2, p2, &ks2);
        }),
        // "First strike. Renown 1. Whenever this creature attacks, if it's renowned, other
        // attacking creatures you control get +1/+1 until end of turn."
        ("Consul's Lieutenant", |t, n| {
            cr!("603.4", "702.112a", "702.112b");
            ruling!(
                "Consul's Lieutenant",
                "Renown won’t trigger when a creature deals combat damage to a planeswalker or another creature."
            );
            let c = t.battlefield(P0, n);
            let b = board(t);
            let home = t.battlefield(P0, "Hill Giant");
            // Not renowned: a planeswalker, then the player.
            let walker = t.battlefield(P1, "Ajani Goldmane");
            charge(t, &[(c, obj(walker))], 0);
            end_combat(t);
            is(t, c, (2, 1), &[K::FirstStrike]);
            my_next(t);
            attack_n(t, &[c, b.mine], 0);
            is(t, b.mine, (2, 2), &[]);
            end_combat(t);
            is(t, c, (3, 2), &[K::FirstStrike]);
            my_next(t);
            attacks(t, &[c, b.mine], 1);
            is(t, c, (3, 2), &[K::FirstStrike]);
            are(t, &[(b.mine, (3, 3)), (home, (3, 3))]);
            over(t, b.mine, (2, 2), &[]);
            // Another creature attacks.
            my_next(t);
            attack_n(t, &[b.mine], 0);
        }),
        // "Trample, haste. Delirium — Whenever this creature attacks, if there are four or more
        // card types among cards in your graveyard, other attacking creatures get +4/+4 until end
        // of turn."
        ("Demolisher Spawn", |t, n| {
            cr!("207.2c", "603.4");
            set_life(t, P1, 60);
            let c = t.battlefield(P0, n);
            let b = board(t);
            let home = t.battlefield(P0, "Hill Giant");
            for x in ["Memnite", "Grizzly Bears", "Shock", "Opt"] {
                t.graveyard(P0, x);
            }
            t.graveyard(P1, "Forest");
            attack_n(t, &[c, b.mine], 0);
            my_next(t);
            let f = t.graveyard(P0, "Forest");
            attacks(t, &[c, b.mine], 1);
            is(t, c, (7, 7), &[K::Trample, K::Haste]);
            are(t, &[(b.mine, (6, 6)), (home, (3, 3))]);
            over(t, b.mine, (2, 2), &[]);
            my_next(t);
            attack_n(t, &[b.mine], 0);
            // Three card types as it resolves.
            my_next(t);
            attack_n(t, &[c, b.mine], 1);
            moves(t, f, Zone::Exile);
            t.resolve_all();
            is(t, b.mine, (2, 2), &[]);
        }),
        // "Pack tactics — Whenever Targ Nar attacks, if you attacked with creatures with total
        // power 6 or greater this combat, attacking creatures get +1/+0 until end of turn."
        ("Targ Nar, Demon-Fang Gnoll", |t, n| {
            cr!("207.2c", "603.4");
            let c = t.battlefield(P0, n);
            let b = board(t);
            let giant = t.battlefield(P0, "Hill Giant");
            let m = t.battlefield(P0, "Memnite");
            // 2 + 3; a 6/4 stays home.
            let wurm = t.battlefield(P0, "Craw Wurm");
            attack_n(t, &[c, giant], 0);
            my_next(t);
            attack_n(t, &[wurm], 0);
            my_next(t);
            // 2 + 3 + 1.
            attack_n(t, &[c, giant, m], 1);
            // What attacked counts, not what still attacks.
            moves(t, m, Zone::Exile);
            t.resolve_all();
            are(
                t,
                &[
                    (c, (3, 2)),
                    (giant, (4, 3)),
                    (wurm, (6, 4)),
                    (b.mine, (2, 2)),
                    (b.theirs, (3, 3)),
                ],
            );
            over(t, c, (2, 2), &[]);
            is(t, giant, (3, 3), &[]);
        }),
        // "Flying. Whenever Firebird attacks, other attacking creatures get +X/+0 until end of
        // turn, where X is Firebird's power."
        ("Firebird, Blazing Ranger", |t, n| {
            cr!("107.1b", "608.2h");
            set_life(t, P1, 60);
            let c = t.battlefield(P0, n);
            let b = board(t);
            let ox = t.battlefield(P0, "Pillarfield Ox");
            let home = t.battlefield(P0, "Hill Giant");
            attack_n(t, &[c, b.mine, ox], 1);
            with_p1p1_on(t, c, 2);
            t.resolve_all();
            is(t, c, (3, 5), &[K::Flying]);
            are(t, &[(b.mine, (5, 2)), (ox, (5, 4)), (home, (3, 3))]);
            over(t, b.mine, (2, 2), &[]);
            // It leaves first: the power it had.
            my_next(t);
            attack_n(t, &[b.mine], 0);
            my_next(t);
            attack_n(t, &[c, b.mine], 1);
            moves(t, c, Zone::Exile);
            t.resolve_all();
            is(t, b.mine, (5, 2), &[]);
            // X is 0 when its power is -1.
            my_next(t);
            let c = t.battlefield(P0, n);
            t.g.add_counters(obj(c), "-1/-1", 2, None);
            attacks(t, &[c, b.mine], 1);
            is(t, c, (-1, 1), &[K::Flying]);
            is(t, b.mine, (2, 2), &[]);
        }),
        // "When this creature enters, create a Food token. Whenever this creature attacks, you
        // may sacrifice a Food. If you do, attacking creatures get +1/+1 and gain trample until
        // end of turn."
        ("Provisions Merchant", |t, n| {
            cr!("118.12", "603.5", "701.21a");
            ruling!(
                "Provisions Merchant",
                "If an effect refers to a Food, it means any Food artifact, not just a Food artifact token."
            );
            let c = etb(t, P0, n);
            let b = board(t);
            let token = t.named_on_battlefield("Food Token")[0];
            let cookie = t.battlefield(P0, "Tough Cookie");
            let theirs = t.battlefield(P1, "Golden Egg");
            my_next(t);
            t.answer_yes(P0, false);
            attacks(t, &[c, b.mine], 1);
            assert_eq!(asked_yes(t, P0), 1);
            are(t, &[(c, (3, 3)), (b.mine, (2, 2))]);
            my_next(t);
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[obj(cookie)]);
            attacks(t, &[c, b.mine], 1);
            offered_choice(
                t,
                &[obj(token), obj(cookie)],
                &[obj(theirs), obj(b.ring), obj(b.mine), obj(c)],
            );
            assert!(t.in_graveyard(P0, "Tough Cookie") && t.on_battlefield(token));
            is(t, c, (4, 4), &[K::Trample]);
            is(t, b.mine, (3, 3), &[K::Trample]);
            is(t, b.theirs, (3, 3), &[]);
            over(t, c, (3, 3), &[]);
            is(t, b.mine, (2, 2), &[]);
            my_next(t);
            attack_n(t, &[b.mine], 0);
            // No Food to sacrifice.
            my_next(t);
            moves(t, token, Zone::Exile);
            t.answer_yes(P0, true);
            attacks(t, &[c], 1);
            is(t, c, (3, 3), &[]);
            assert!(t.on_battlefield(b.ring));
        }),
    ]);
}

/// "Whenever this creature attacks, another target creature you control gets ... until end of
/// turn." The target is a Grizzly Bears that stays home.
fn another_of_yours(t: &mut TestGame, n: &str, was: ((i32, i32), &[K]), now: ((i32, i32), &[K])) {
    let c = t.battlefield(P0, n);
    let b = board(t);
    let ox = t.battlefield(P0, "Pillarfield Ox");
    aim(t, b.mine);
    attacks(t, &[c], 1);
    offers(
        t,
        &[obj(b.mine), obj(ox)],
        &[obj(c), obj(b.theirs), obj(b.ring)],
    );
    is(t, b.mine, now.0, now.1);
    is(t, c, was.0, was.1);
    is(t, ox, (2, 4), &[]);
    over(t, b.mine, (2, 2), &[]);
    my_next(t);
    attack_n(t, &[ox], 0);
    // No other creature of yours to target.
    my_next(t);
    moves(t, b.mine, Zone::Exile);
    moves(t, ox, Zone::Exile);
    attack_n(t, &[c], 0);
}

#[test]
fn pumps_another_target_when_it_attacks() {
    cr!("508.3a", "115.1d", "603.2", "611.2a", "514.2", "613.4c");
    cases(&[
        // "This creature must be blocked if able. Whenever this creature attacks, another target
        // Elf you control gets +2/+1 until end of turn."
        ("Vinebred Brawler", |t, n| {
            let c = t.battlefield(P0, n);
            // No other Elf of yours. (Nothing can block yet.)
            let mine = t.battlefield(P0, "Grizzly Bears");
            attack_n(t, &[c], 0);
            my_next(t);
            let e = t.battlefield(P0, "Elvish Warrior");
            let e2 = t.battlefield(P0, "Elvish Warrior");
            let theirs = t.battlefield(P1, "Elvish Warrior");
            tap(t, theirs);
            attack_n(t, &[e], 0);
            my_next(t);
            aim(t, e);
            attacks(t, &[c], 1);
            offers(t, &[obj(e), obj(e2)], &[obj(c), obj(theirs), obj(mine)]);
            are(
                t,
                &[(e, (4, 4)), (e2, (2, 3)), (c, (4, 2)), (theirs, (2, 3))],
            );
            over(t, e, (2, 3), &[]);
        }),
        // "First strike, haste. Whenever this creature attacks, another target attacking Knight
        // you control gets +1/+0 until end of turn."
        ("Fervent Champion", |t, n| {
            let c = t.battlefield(P0, n);
            let b = board(t);
            let k = t.battlefield(P0, "Benalish Cavalry");
            let k2 = t.battlefield(P0, "Benalish Cavalry");
            let home = t.battlefield(P0, "Benalish Cavalry");
            attack_n(t, &[c, b.mine], 0);
            my_next(t);
            attack_n(t, &[k], 0);
            my_next(t);
            aim(t, k);
            attacks(t, &[c, b.mine, k, k2], 1);
            offers(t, &[obj(k), obj(k2)], &[obj(c), obj(b.mine), obj(home)]);
            is(t, k, (3, 2), &[K::Flanking]);
            is(t, k2, (2, 2), &[K::Flanking]);
            is(t, c, (1, 1), &[K::FirstStrike, K::Haste]);
            over(t, k, (2, 2), &[K::Flanking]);
            // It isn't attacking as the ability resolves.
            my_next(t);
            aim(t, k);
            attack_n(t, &[c, k], 1);
            mtg_engine::combat::remove_from_combat(&mut t.g, k);
            t.resolve_all();
            is(t, k, (2, 2), &[K::Flanking]);
        }),
        // "{2}{R}{G}: This land becomes a 3/4 red and green Dinosaur creature until end of turn.
        // Whenever this land attacks, another target attacking creature gets +2/+0 until end of
        // turn. Untap that creature."
        ("Restless Ridgeline", |t, n| {
            cr!("608.2c", "701.26b");
            ruling!(
                "Restless Ridgeline",
                "If this becomes a creature because of an effect other than its own ability, its last ability will still trigger whenever it attacks."
            );
            let c = t.battlefield(P0, n);
            let b = board(t);
            let ox = t.battlefield(P0, "Pillarfield Ox");
            let home = t.battlefield(P0, "Hill Giant");
            t.lands(P0, "Mountain", 2);
            t.lands(P0, "Forest", 2);
            act(t, P0, c, "becomes a 3/4", &[]).expect("animated");
            t.resolve_all();
            is(t, c, (3, 4), &[]);
            untap(t, c);
            aim(t, b.mine);
            attacks(t, &[c, b.mine, ox], 1);
            offers(
                t,
                &[obj(b.mine), obj(ox)],
                &[obj(c), obj(home), obj(b.theirs)],
            );
            are(t, &[(b.mine, (4, 2)), (ox, (2, 4)), (c, (3, 4))]);
            assert!(!tapped(t, b.mine) && tapped(t, ox) && tapped(t, c));
            over(t, b.mine, (2, 2), &[]);
            // A creature because of Natural Affinity.
            my_next(t);
            attack_n(t, &[ox], 0);
            my_next(t);
            casts(t, P0, "Natural Affinity", &[], 0);
            is(t, c, (2, 2), &[]);
            untap(t, c);
            aim(t, ox);
            attacks(t, &[c, ox], 1);
            is(t, ox, (4, 4), &[]);
            assert!(!tapped(t, ox));
        }),
        // "Angelo Cannon — Whenever Rinoa Heartilly attacks, another target creature you control
        // gets +1/+1 until end of turn for each creature you control."
        ("Rinoa Heartilly", |t, n| {
            cr!("608.2h");
            let c = t.battlefield(P0, n);
            let b = board(t);
            t.battlefield(P0, "Pillarfield Ox");
            aim(t, b.mine);
            attack_n(t, &[c], 1);
            // Counted as it resolves: Rinoa, the Bears, the Ox and this one.
            let last = t.battlefield(P0, "Memnite");
            t.resolve_all();
            offers(t, &[obj(b.mine)], &[obj(c), obj(b.theirs), obj(b.ring)]);
            are(t, &[(b.mine, (6, 6)), (c, (4, 4)), (last, (1, 1))]);
            moves(t, last, Zone::Exile);
            is(t, b.mine, (6, 6), &[]);
            over(t, b.mine, (2, 2), &[]);
            my_next(t);
            attack_n(t, &[b.mine], 0);
        }),
        // "Whenever this creature attacks, another target creature you control gets +1/+1 until
        // end of turn. Unearth {W}."
        ("Yotian Frontliner", |t, n| {
            another_of_yours(t, n, ((1, 1), &[]), ((3, 3), &[]));
        }),
        // "Trample. Whenever this creature attacks, another target creature you control gets
        // +2/+0 and gains trample until end of turn."
        ("Oliphaunt", |t, n| {
            another_of_yours(t, n, ((6, 4), &[K::Trample]), ((4, 2), &[K::Trample]));
        }),
        // "Trample. Whenever this creature attacks, another target creature you control gets
        // +2/+2 and gains trample until end of turn."
        ("Eel-Hounds", |t, n| {
            another_of_yours(t, n, ((4, 2), &[K::Trample]), ((4, 4), &[K::Trample]));
        }),
        // "Haste. Whenever Amy Rose attacks, attach up to one target Equipment to her. Then up to
        // one other target attacking creature gets +X/+0 until end of turn, where X is Amy Rose's
        // power."
        ("Amy Rose", |t, n| {
            cr!("107.1b", "115.6", "608.2c", "608.2h", "701.3a");
            interp!("other-target-than-the-last-of-its-kind");
            set_life(t, P1, 60);
            let c = t.battlefield(P0, n);
            let b = board(t);
            let home = t.battlefield(P0, "Hill Giant");
            let e = t.battlefield(P0, "Bonesplitter");
            let theirs = t.battlefield(P1, "Bonesplitter");
            t.answer_targets(P0, &[]);
            t.answer_targets(P0, &[]);
            attacks(t, &[c, b.mine], 1);
            is(t, c, (3, 3), &[K::Haste]);
            is(t, b.mine, (2, 2), &[]);
            my_next(t);
            // Only the second.
            t.answer_targets(P0, &[]);
            aim(t, b.mine);
            attacks(t, &[c, b.mine], 1);
            is(t, c, (3, 3), &[K::Haste]);
            is(t, b.mine, (5, 2), &[]);
            my_next(t);
            // Both: her power counts the Equipment.
            let ox = t.battlefield(P0, "Pillarfield Ox");
            aim(t, e);
            aim(t, b.mine);
            attacks(t, &[c, b.mine, ox], 1);
            among(
                t,
                &choice_back(t, 1),
                &[obj(e), obj(theirs)],
                &[obj(b.ring), obj(b.mine)],
            );
            among(
                t,
                &choice_back(t, 0),
                &[obj(b.mine), obj(ox)],
                &[obj(c), obj(home), obj(e)],
            );
            let n = super::vg4d_common::bounds(t);
            assert_eq!(n[n.len() - 2..], [(0, 1), (0, 1)], "up to one each");
            is(t, c, (5, 3), &[K::Haste]);
            are(t, &[(b.mine, (7, 2)), (ox, (2, 4)), (home, (3, 3))]);
            over(t, b.mine, (2, 2), &[]);
            is(t, c, (5, 3), &[K::Haste]);
            // An opponent's Equipment, and nothing else.
            my_next(t);
            aim(t, theirs);
            t.answer_targets(P0, &[]);
            attacks(t, &[c, b.mine], 1);
            is(t, c, (7, 3), &[K::Haste]);
            is(t, b.mine, (2, 2), &[]);
            assert_eq!(t.obj_now(theirs).controller, P1);
            my_next(t);
            attack_n(t, &[b.mine], 0);
            // "Target creature gets -4/-0 until end of turn": X is 0 when her power is -1.
            my_next(t);
            vanish(t, theirs);
            attach(t, e, home);
            t.answer_targets(P0, &[]);
            aim(t, b.mine);
            attack_n(t, &[c, b.mine], 1);
            cast_n(t, P0, "Befuddle", &[obj(c)], 0);
            t.resolve_all();
            is(t, c, (-1, 3), &[K::Haste]);
            is(t, b.mine, (2, 2), &[]);
        }),
        // "Menace. When this creature enters, you get {E}{E}. Whenever this creature attacks, you
        // may pay {E}. If you do, another target attacking creature gets +1/+0 and gains menace
        // until end of turn."
        ("Smelted Chargebug", |t, n| {
            cr!("107.14", "118.12", "603.5", "608.2b");
            ruling!(
                "Smelted Chargebug",
                "each permanent that it targets has become an illegal target, the spell or ability won't resolve. You can't pay any {E} even if you want to."
            );
            let c = etb(t, P0, n);
            let b = board(t);
            let home = t.battlefield(P0, "Hill Giant");
            let ox = t.battlefield(P0, "Pillarfield Ox");
            assert_eq!(energy(t), 2);
            tempt_p1(t);
            my_next(t);
            attack_n(t, &[c], 0);
            my_next(t);
            t.answer_yes(P0, true);
            aim(t, b.mine);
            attacks(t, &[c, b.mine, ox], 1);
            offers(
                t,
                &[obj(b.mine), obj(ox)],
                &[obj(c), obj(home), obj(b.theirs)],
            );
            assert_eq!((energy(t), asked_yes(t, P0)), (1, 1));
            is(t, b.mine, (3, 2), &[K::Menace]);
            is(t, ox, (2, 4), &[]);
            is(t, c, (1, 3), &[K::Menace]);
            over(t, b.mine, (2, 2), &[]);
            my_next(t);
            t.answer_yes(P0, false);
            aim(t, b.mine);
            attacks(t, &[c, b.mine], 1);
            assert_eq!((energy(t), asked_yes(t, P0)), (1, 2));
            is(t, b.mine, (2, 2), &[]);
            my_next(t);
            attack_n(t, &[b.mine], 0);
            // The target is gone.
            my_next(t);
            t.answer_yes(P0, true);
            aim(t, b.mine);
            attack_n(t, &[c, b.mine], 1);
            moves(t, b.mine, Zone::Exile);
            t.resolve_all();
            assert_eq!((energy(t), asked_yes(t, P0)), (1, 2), "not asked");
            p1_unasked(t);
        }),
    ]);
}

#[test]
fn changes_a_target_when_it_attacks() {
    cr!("508.3a", "115.1d", "603.2", "611.2a", "514.2", "613.4c");
    cases(&[
        // "Prototype {2}{G}{G} — 2/5. Whenever this creature attacks, target attacking creature
        // gets +X/+0 until end of turn, where X is this creature's power."
        ("Iron-Craw Crusher", |t, n| {
            cr!("107.1b", "608.2h", "702.160a");
            set_life(t, P1, 60);
            let c = t.battlefield(P0, n);
            let b = board(t);
            let home = t.battlefield(P0, "Hill Giant");
            aim(t, b.mine);
            attacks(t, &[c, b.mine], 1);
            offers(
                t,
                &[obj(b.mine), obj(c)],
                &[obj(home), obj(b.theirs), obj(b.ring)],
            );
            are(t, &[(b.mine, (6, 2)), (c, (4, 6))]);
            over(t, b.mine, (2, 2), &[]);
            my_next(t);
            // Itself.
            aim(t, c);
            attacks(t, &[c, b.mine], 1);
            are(t, &[(b.mine, (2, 2)), (c, (8, 6))]);
            over(t, c, (4, 6), &[]);
            // X is 0 when its power is -1 (CR 107.1b).
            my_next(t);
            t.g.add_counters(obj(c), "-1/-1", 5, None);
            aim(t, b.mine);
            attacks(t, &[c, b.mine], 1);
            are(t, &[(b.mine, (2, 2)), (c, (-1, 1))]);
            my_next(t);
            attack_n(t, &[b.mine], 0);
            // Cast prototyped: a green 2/5.
            my_next(t);
            let card = t.hand(P0, n);
            t.lands(P0, "Forest", 4);
            let s = cast_card_as(t, P0, card, CastMethod::Keyword(K::Prototype), &[], 0);
            t.resolve_all();
            let small = t.g.current(s);
            is(t, small, (2, 5), &[]);
            my_next(t);
            aim(t, b.mine);
            attacks(t, &[small, b.mine], 1);
            are(t, &[(b.mine, (4, 2)), (small, (2, 5))]);
        }),
        // "Whenever this creature attacks, target creature an opponent controls gets -1/-1 until
        // end of turn. Encore {3}{B}."
        ("Briarblade Adept", |t, n| {
            cr!("704.5f");
            *t = TestGame::new(3);
            let c = t.battlefield(P0, n);
            let b = board(t);
            let theirs = t.battlefield(P2, "Craw Wurm");
            let rock = t.battlefield(P2, "Sol Ring");
            aim(t, theirs);
            charge(t, &[(c, pl(P1)), (b.mine, pl(P1))], 1);
            t.resolve_all();
            offers(
                t,
                &[obj(theirs), obj(b.theirs)],
                &[obj(c), obj(b.mine), obj(b.ring), obj(rock)],
            );
            are(t, &[(theirs, (5, 3)), (b.theirs, (3, 3)), (c, (3, 4))]);
            over(t, theirs, (6, 4), &[]);
            my_next(t);
            attack_n(t, &[b.mine], 0);
            my_next(t);
            let small = t.battlefield(P1, "Memnite");
            aim(t, small);
            charge(t, &[(c, pl(P1))], 1);
            t.resolve_all();
            assert!(t.in_graveyard(P1, "Memnite"));
        }),
        // "Whenever this creature attacks, target creature an opponent controls gets -X/-0 until
        // end of turn, where X is the number of artifacts you control."
        ("Escaped Experiment", |t, n| {
            cr!("608.2h", "107.1b");
            let c = t.battlefield(P0, n);
            let b = board(t);
            let wurm = t.battlefield(P1, "Craw Wurm");
            let rock = t.battlefield(P1, "Sol Ring");
            aim(t, wurm);
            attack_n(t, &[c, b.mine], 1);
            // Itself, the Sol Ring and this one, counted as it resolves.
            let egg = t.battlefield(P0, "Golden Egg");
            t.resolve_all();
            offers(
                t,
                &[obj(wurm), obj(b.theirs)],
                &[obj(c), obj(b.mine), obj(b.ring), obj(rock)],
            );
            are(t, &[(wurm, (3, 4)), (b.theirs, (3, 3)), (c, (2, 1))]);
            moves(t, egg, Zone::Exile);
            is(t, wurm, (3, 4), &[]);
            over(t, wurm, (6, 4), &[]);
            my_next(t);
            attack_n(t, &[b.mine], 0);
            // A power below 0: it deals no damage.
            my_next(t);
            let m = t.battlefield(P1, "Memnite");
            aim(t, m);
            attacks(t, &[c], 1);
            is(t, m, (-1, 1), &[]);
            blocks_n(t, &[(m, c)], 0);
            end_combat(t);
            assert!(!t.on_battlefield(m));
            assert_eq!(damage(t, c), 0);
            // P0 controls no artifact any more: X is 0.
            my_next(t);
            aim(t, wurm);
            attack_n(t, &[c], 1);
            away(t, c);
            away(t, b.ring);
            t.resolve_all();
            is(t, wurm, (6, 4), &[]);
        }),
        // "Whenever this creature attacks, target creature defending player controls gets -3/-0
        // until end of turn."
        ("Spring Splasher", |t, n| {
            cr!("508.5", "508.5a");
            *t = TestGame::new(3);
            let c = t.battlefield(P0, n);
            let b = board(t);
            let wurm = t.battlefield(P2, "Craw Wurm");
            let ox = t.battlefield(P2, "Pillarfield Ox");
            let walker = t.battlefield(P2, "Ajani Goldmane");
            // P2's planeswalker is attacked: P2 is the defending player for the Splasher.
            aim(t, wurm);
            charge(t, &[(c, obj(walker)), (b.mine, pl(P1))], 1);
            t.resolve_all();
            offers(
                t,
                &[obj(wurm), obj(ox)],
                &[obj(b.theirs), obj(b.mine), obj(c), obj(walker)],
            );
            are(t, &[(wurm, (3, 4)), (ox, (2, 4)), (b.theirs, (3, 3))]);
            over(t, wurm, (6, 4), &[]);
            my_next(t);
            aim(t, b.theirs);
            charge(t, &[(c, pl(P1)), (b.mine, pl(P2))], 1);
            t.resolve_all();
            offers(t, &[obj(b.theirs)], &[obj(wurm)]);
            are(t, &[(wurm, (6, 4)), (b.theirs, (0, 3))]);
            my_next(t);
            attack_n(t, &[b.mine], 0);
        }),
        // "Whenever this creature attacks, up to five target creatures each get -1/-1 until end
        // of turn."
        ("Nefashu", |t, n| {
            cr!("115.3", "115.6", "704.5f");
            let c = t.battlefield(P0, n);
            let b = board(t);
            let ox = t.battlefield(P0, "Pillarfield Ox");
            let wurm = t.battlefield(P1, "Craw Wurm");
            let m = t.battlefield(P1, "Memnite");
            let left = t.battlefield(P1, "Hill Giant");
            t.answer_targets(P0, &[b.mine, ox, wurm, m, c].map(obj));
            attacks(t, &[c], 1);
            offers_n(
                t,
                (0, 5),
                &[obj(c), obj(b.theirs), obj(left)],
                &[obj(b.ring), pl(P1)],
            );
            are(
                t,
                &[
                    (b.mine, (1, 1)),
                    (ox, (1, 3)),
                    (wurm, (5, 3)),
                    (c, (4, 2)),
                    (left, (3, 3)),
                    (b.theirs, (3, 3)),
                ],
            );
            assert!(t.in_graveyard(P1, "Memnite"));
            over(t, wurm, (6, 4), &[]);
            my_next(t);
            t.answer_targets(P0, &[]);
            attacks(t, &[c, b.mine], 1);
            are(t, &[(c, (5, 3)), (b.mine, (2, 2)), (wurm, (6, 4))]);
            my_next(t);
            attack_n(t, &[ox], 0);
        }),
        // "Flying. Whenever this creature attacks, up to one target creature gets -1/-0 until end
        // of turn."
        ("Ant-Man's Air Force", |t, n| {
            cr!("115.6");
            let c = t.battlefield(P0, n);
            let b = board(t);
            aim(t, b.theirs);
            attacks(t, &[c, b.mine], 1);
            offers_n(
                t,
                (0, 1),
                &[obj(b.theirs), obj(b.mine), obj(c)],
                &[obj(b.ring), pl(P1)],
            );
            are(t, &[(b.theirs, (2, 3)), (b.mine, (2, 2))]);
            is(t, c, (2, 1), &[K::Flying]);
            over(t, b.theirs, (3, 3), &[]);
            my_next(t);
            t.answer_targets(P0, &[]);
            attacks(t, &[c], 1);
            are(t, &[(b.theirs, (3, 3)), (b.mine, (2, 2))]);
            my_next(t);
            attack_n(t, &[b.mine], 0);
        }),
    ]);
}

/// "You may exert this creature as it attacks. When you do, ... until end of turn." Declined,
/// then exerted; `all`: creatures you control are affected, not only the creature itself.
fn exerts(t: &mut TestGame, n: &str, was: ((i32, i32), &[K]), now: ((i32, i32), &[K]), all: bool) {
    let c = t.battlefield(P0, n);
    let b = board(t);
    let land = t.battlefield(P0, "Mishra's Factory");
    t.answer_yes(P0, false);
    attack_n(t, &[c, b.mine], 0);
    assert_eq!(asked_yes(t, P0), 1);
    assert!(!t.obj_now(c).exerted);
    is(t, c, was.0, was.1);
    my_next(t);
    assert!(!tapped(t, c));
    attack_n(t, &[b.mine], 0);
    assert_eq!(asked_yes(t, P0), 1, "only as this creature attacks");
    my_next(t);
    t.answer_yes(P0, true);
    attack_n(t, &[c], 1);
    assert_eq!(asked_yes(t, P0), 2);
    assert!(t.obj_now(c).exerted);
    is(t, c, was.0, was.1);
    t.resolve_all();
    is(t, c, now.0, now.1);
    let bears = if all { (3, 3) } else { (2, 2) };
    let late = t.battlefield(P0, "Grizzly Bears");
    are(t, &[(b.mine, bears), (b.theirs, (3, 3)), (late, (2, 2))]);
    wakes_unchanged(t, land);
    over(t, c, was.0, was.1);
    is(t, b.mine, (2, 2), &[]);
    // It doesn't untap in the next untap step, and does in the one after.
    my_next(t);
    assert!(tapped(t, c) && !tapped(t, b.mine));
    my_next(t);
    assert!(!tapped(t, c));
}

#[test]
fn pumps_when_it_is_exerted() {
    cr!("508.1g", "603.12", "611.2a", "514.2", "613.4c", "701.43a", "701.43d");
    cases(&[
        // "Flying. You may exert this creature as it attacks. When you do, creatures you control
        // get +1/+1 until end of turn."
        ("Tah-Crop Elite", |t, n| {
            cr!("611.2c");
            ruling!(
                "Tah-Crop Elite",
                "Any abilities that trigger on exerting an attacking creature will resolve before blockers are declared."
            );
            exerts(t, n, ((2, 2), &[K::Flying]), ((3, 3), &[K::Flying]), true);
        }),
        // "You may exert this creature as it attacks. When you do, it gets +1/+0 and gains
        // deathtouch until end of turn."
        ("Bitterblade Warrior", |t, n| {
            ruling!(
                "Bitterblade Warrior",
                "Any abilities that trigger on exerting an attacking creature will resolve before blockers are declared."
            );
            exerts(t, n, ((2, 2), &[]), ((3, 2), &[K::Deathtouch]), false);
        }),
        // "You may exert this creature as it attacks. When you do, it gets +1/+0 and gains first
        // strike until end of turn."
        ("Rhet-Crop Spearmaster", |t, n| {
            ruling!(
                "Rhet-Crop Spearmaster",
                "Any abilities that trigger on exerting an attacking creature will resolve before blockers are declared."
            );
            exerts(t, n, ((3, 1), &[]), ((4, 1), &[K::FirstStrike]), false);
        }),
        // "You may exert this creature as it attacks. When you do, it gets +1/+1 and gains flying
        // until end of turn."
        ("Gust Walker", |t, n| {
            ruling!(
                "Gust Walker",
                "Any abilities that trigger on exerting an attacking creature will resolve before blockers are declared."
            );
            exerts(t, n, ((2, 2), &[]), ((3, 3), &[K::Flying]), false);
        }),
        // "Menace. You may exert this creature as it attacks. When you do, it gets +2/+0 until end
        // of turn."
        ("Khenra Scrapper", |t, n| {
            ruling!(
                "Khenra Scrapper",
                "Any abilities that trigger on exerting an attacking creature will resolve before blockers are declared."
            );
            exerts(t, n, ((2, 3), &[K::Menace]), ((4, 3), &[K::Menace]), false);
        }),
    ]);
}
