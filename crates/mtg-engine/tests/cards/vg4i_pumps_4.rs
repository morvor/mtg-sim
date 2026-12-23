//! Structure-coverage tests (item `verified-gap-4`): abilities that trigger when a creature
//! blocks, becomes blocked, becomes tapped, mutates or enters, and change power and toughness
//! until end of turn.

use super::vg3_common::*;
use super::vg4i_common::*;
use mtg_engine::*;

#[test]
fn changes_when_it_blocks_or_becomes_blocked() {
    cr!("509.3f", "603.2", "611.2a", "514.2", "613.4c");
    cases(&[
        // "Flying. Whenever this creature becomes blocked by a nonartifact, non-Dragon creature,
        // that creature gets -X/-0 until end of turn, where X is half the creature's power,
        // rounded down."
        ("Catacomb Dragon", |t, n| {
            cr!("509.3d", "608.2h");
            let c = t.battlefield(P0, n);
            let b = board(t);
            let drake = t.battlefield(P1, "Phantom Monster");
            let spider = t.battlefield(P1, "Giant Spider");
            let thopter = t.battlefield(P1, "Ornithopter");
            let dragon = t.battlefield(P1, "Shivan Dragon");
            attack_n(t, &[c], 0);
            blocks_n(t, &[(thopter, c), (dragon, c)], 0);
            is(t, dragon, (5, 5), &[K::Flying]);
            t.g.destroy(thopter, None);
            my_next(t);
            assert!(!t.on_battlefield(c), "the Shivan Dragon's 5 damage");
            let c = t.battlefield(P0, n);
            attack_n(t, &[c, b.mine], 0);
            let hawk = t.battlefield(P1, "Suntail Hawk");
            let v = [(drake, c), (spider, c), (hawk, c), (b.theirs, b.mine)];
            blocks_n(t, &v, 3);
            // Half of the power each has as its ability resolves: 5 and 2.
            with_p1p1_on(t, drake, 2);
            t.resolve_all();
            is(t, drake, (3, 5), &[K::Flying]);
            is(t, spider, (1, 4), &[K::Reach]);
            is(t, hawk, (1, 1), &[K::Flying]);
            is(t, c, (4, 4), &[K::Flying]);
            is(t, b.theirs, (3, 3), &[]);
            with_p1p1_on(t, spider, 2);
            is(t, spider, (3, 6), &[K::Reach]);
            over(t, spider, (4, 6), &[K::Reach]);
        }),
        // "Whenever this creature becomes blocked by an artifact creature, this creature gets
        // +3/+3 until end of turn."
        ("Tel-Jilad Wolf", |t, n| {
            cr!("509.3d");
            let c = t.battlefield(P0, n);
            let b = board(t);
            let m1 = t.battlefield(P1, "Memnite");
            let m2 = t.battlefield(P1, "Ornithopter");
            // By a nonartifact creature, while another attacker is blocked by an artifact one.
            attack_n(t, &[c, b.mine], 0);
            blocks_n(t, &[(b.theirs, c), (m2, b.mine)], 0);
            t.g.destroy(b.theirs, None);
            my_next(t);
            let ox = t.battlefield(P1, "Pillarfield Ox");
            attack_n(t, &[c], 0);
            blocks_n(t, &[(m1, c)], 1);
            t.resolve_all();
            is(t, c, (5, 5), &[]);
            over(t, c, (2, 2), &[]);
            // Once for each of them.
            my_next(t);
            let m1 = t.battlefield(P1, "Memnite");
            let m2 = t.battlefield(P1, "Memnite");
            attack_n(t, &[c], 0);
            blocks_n(t, &[(m1, c), (m2, c), (ox, c)], 2);
            t.resolve_all();
            is(t, c, (8, 8), &[]);
            is(t, m1, (1, 1), &[]);
            // Blocking one isn't becoming blocked.
            next_turn(t);
            is(t, c, (2, 2), &[]);
            let m3 = t.battlefield(P1, "Memnite");
            next_main(t, P1);
            attack_n(t, &[m3], 0);
            blocks_n(t, &[(c, m3)], 0);
        }),
        // "Flying. Whenever this creature blocks a creature without flying, this creature gets
        // +1/+0 and gains first strike until end of turn."
        ("Crimson Roc", |t, n| {
            cr!("509.3b");
            let c = t.battlefield(P0, n);
            let b = board(t);
            let drake = t.battlefield(P1, "Ornithopter");
            let spider = t.battlefield(P1, "Canopy Spider");
            next_main(t, P1);
            attack_n(t, &[drake, b.theirs], 0);
            blocks_n(t, &[(c, drake), (b.mine, b.theirs)], 0);
            is(t, c, (2, 2), &[K::Flying]);
            my_next(t);
            let giant = t.battlefield(P1, "Hill Giant");
            next_main(t, P1);
            attack_n(t, &[giant], 0);
            blocks_n(t, &[(c, giant)], 1);
            t.resolve_all();
            is(t, c, (3, 2), &[K::Flying, K::FirstStrike]);
            is(t, giant, (3, 3), &[]);
            // First strike kills the 3/3 before it deals damage.
            end_combat(t);
            assert!(!t.on_battlefield(giant) && t.on_battlefield(c));
            over(t, c, (2, 2), &[K::Flying]);
            // Becoming blocked by a creature without flying.
            my_next(t);
            attack_n(t, &[c], 0);
            blocks_n(t, &[(spider, c)], 0);
        }),
        // "Flying. Whenever this creature blocks or becomes blocked by a creature, that creature
        // gets +1/+1 until end of turn."
        ("Flailing Drake", |t, n| {
            cr!("509.3b", "509.3d");
            let c = t.battlefield(P0, n);
            let b = board(t);
            let spider = t.battlefield(P1, "Giant Spider");
            let thopter = t.battlefield(P1, "Ornithopter");
            attack_n(t, &[c, b.mine], 0);
            blocks_n(t, &[(b.theirs, b.mine)], 0);
            my_next(t);
            attack_n(t, &[c], 0);
            blocks_n(t, &[(spider, c), (thopter, c)], 2);
            t.resolve_all();
            is(t, spider, (3, 5), &[K::Reach]);
            is(t, thopter, (1, 3), &[K::Flying]);
            is(t, c, (2, 3), &[K::Flying]);
            over(t, spider, (2, 4), &[K::Reach]);
            assert!(!t.on_battlefield(c), "3 and 1 damage");
            let c = t.battlefield(P0, n);
            let wurm = t.battlefield(P1, "Craw Wurm");
            let ox = t.battlefield(P0, "Pillarfield Ox");
            next_main(t, P1);
            attack_n(t, &[wurm, spider], 0);
            blocks_n(t, &[(c, wurm), (ox, spider)], 1);
            t.resolve_all();
            is(t, wurm, (7, 5), &[]);
            is(t, spider, (2, 4), &[K::Reach]);
            is(t, c, (2, 3), &[K::Flying]);
            over(t, wurm, (6, 4), &[]);
        }),
        // "Wither. Whenever this creature blocks or becomes blocked, it gets -3/-0 until end of
        // turn."
        ("Slinking Giant", |t, n| {
            cr!("509.3a", "509.3c");
            let c = t.battlefield(P0, n);
            let b = board(t);
            let ox = t.battlefield(P1, "Pillarfield Ox");
            let wurm = t.battlefield(P1, "Craw Wurm");
            attack_n(t, &[c, b.mine], 0);
            blocks_n(t, &[(ox, b.mine)], 0);
            is(t, c, (4, 4), &[K::Wither]);
            my_next(t);
            // Once, though blocked by two creatures.
            let m = t.battlefield(P1, "Memnite");
            attack_n(t, &[c], 0);
            blocks_n(t, &[(ox, c), (m, c)], 1);
            t.resolve_all();
            is(t, c, (1, 4), &[K::Wither]);
            is(t, ox, (2, 4), &[]);
            over(t, c, (4, 4), &[K::Wither]);
            next_main(t, P1);
            attack_n(t, &[wurm], 0);
            blocks_n(t, &[(c, wurm)], 1);
            t.resolve_all();
            is(t, c, (1, 4), &[K::Wither]);
            is(t, wurm, (6, 4), &[]);
        }),
    ]);
}

#[test]
fn pumps_another_when_it_becomes_tapped() {
    cr!("603.2e", "701.26a", "115.1d", "611.2a", "514.2", "613.4c");
    cases(&[
        // "Flying. Whenever this creature becomes tapped, another target Merfolk you control gets
        // +2/+0 until end of turn."
        ("Tributary Vaulter", |t, n| {
            let c = t.battlefield(P0, n);
            let b = board(t);
            t.g.tap(c);
            stacked(t, 0, "no other Merfolk of yours");
            let m = t.battlefield(P0, "Merfolk of the Pearl Trident");
            let m2 = t.battlefield(P0, "Merfolk of the Pearl Trident");
            let theirs = t.battlefield(P1, "Merfolk of the Pearl Trident");
            // Already tapped; another creature becomes tapped; it becomes untapped.
            t.g.tap(c);
            stacked(t, 0, "it was tapped");
            t.g.tap(m);
            stacked(t, 0, "another creature became tapped");
            t.g.untap(c);
            stacked(t, 0, "it became untapped");
            aim(t, m);
            t.g.tap(c);
            stacked(t, 1, "it became tapped");
            t.resolve_all();
            offers(t, &[obj(m), obj(m2)], &[obj(c), obj(theirs), obj(b.mine)]);
            are(t, &[(m, (3, 1)), (m2, (1, 1)), (theirs, (1, 1))]);
            is(t, c, (1, 3), &[K::Flying]);
            over(t, m, (1, 1), &[]);
            // Attacking taps it.
            my_next(t);
            aim(t, m);
            attacks(t, &[c], 1);
            is(t, m, (3, 1), &[]);
        }),
        // "Domain — Whenever Radha becomes tapped, another target creature you control gets +X/+X
        // until end of turn, where X is the number of basic land types among lands you control."
        ("Radha, Coalition Warlord", |t, n| {
            cr!("207.2c", "305.6", "608.2h");
            ruling!(
                "Radha, Coalition Warlord",
                "Land types other than basic land types (such as Desert) don't contribute to domain abilities."
            );
            ruling!(
                "Radha, Coalition Warlord",
                "not how many lands you control or how many of any type"
            );
            let c = t.battlefield(P0, n);
            let b = board(t);
            let ox = t.battlefield(P0, "Pillarfield Ox");
            for l in ["Tundra", "Forest", "Forest", "Boros Guildgate", "Desert"] {
                t.battlefield(P0, l);
            }
            t.battlefield(P1, "Swamp");
            t.battlefield(P1, "Mountain");
            aim(t, b.mine);
            attack_n(t, &[c], 1);
            t.resolve_all();
            offers(
                t,
                &[obj(b.mine), obj(ox)],
                &[obj(c), obj(b.theirs), obj(b.ring)],
            );
            are(t, &[(b.mine, (5, 5)), (ox, (2, 4)), (c, (3, 3))]);
            // Counted once.
            t.battlefield(P0, "Swamp");
            is(t, b.mine, (5, 5), &[]);
            over(t, b.mine, (2, 2), &[]);
            my_next(t);
            attack_n(t, &[b.mine], 0);
            my_next(t);
            aim(t, b.mine);
            t.g.tap(c);
            stacked(t, 1, "it became tapped");
            t.resolve_all();
            is(t, b.mine, (6, 6), &[]);
            // Without lands X is 0.
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            aim(&mut t, b);
            attacks(&mut t, &[c], 1);
            is(&t, b, (2, 2), &[]);
        }),
    ]);
}

/// The creature spell `s` on top of the stack resolves; exactly `n` abilities trigger as the
/// creature enters, and resolve. Returns the permanent.
#[track_caller]
fn arrives(t: &mut TestGame, s: ObjectId, n: usize) -> ObjectId {
    t.resolve();
    stacked(t, n, "the spell resolved");
    t.resolve_all();
    t.g.current(s)
}

#[test]
fn changes_when_something_enters_or_mutates() {
    cr!("603.2", "611.2a", "514.2", "613.4c");
    cases(&[
        // "Deathtouch, lifelink. Whenever Syr Vondam enters or attacks, other creatures you
        // control get +1/+0 and gain deathtouch until end of turn."
        ("Syr Vondam, the Lucent", |t, n| {
            cr!("603.6a", "508.3a", "611.2c");
            let b = board(t);
            let c = enters(t, P0, n, 1);
            const KS: [K; 2] = [K::Deathtouch, K::Lifelink];
            is(t, c, (4, 4), &KS);
            is(t, b.mine, (3, 2), &[K::Deathtouch]);
            is(t, b.theirs, (3, 3), &[]);
            assert!(!kw(t, b.ring, K::Deathtouch), "it isn't a creature");
            // One that enters later isn't affected, and doesn't make it trigger.
            let ox = enters(t, P0, "Pillarfield Ox", 0);
            is(t, ox, (2, 4), &[]);
            over(t, b.mine, (2, 2), &[]);
            my_next(t);
            attack_n(t, &[b.mine], 0);
            my_next(t);
            attacks(t, &[c], 1);
            is(t, c, (4, 4), &KS);
            is(t, b.mine, (3, 2), &[K::Deathtouch]);
            is(t, ox, (3, 4), &[K::Deathtouch]);
            is(t, b.theirs, (3, 3), &[]);
            over(t, ox, (2, 4), &[]);
        }),
        // "Whenever this creature mutates, target creature an opponent controls gets -2/-2 until
        // end of turn."
        ("Zagoth Mamba", |t, n| {
            cr!("702.140c", "702.140e", "115.1d");
            let c = t.battlefield(P0, n);
            let b = board(t);
            let wurm = t.battlefield(P1, "Craw Wurm");
            let rock = t.battlefield(P1, "Sol Ring");
            // Another creature mutates.
            mutate(t, "Dreamtail Heron", "Island", 4, b.mine, true);
            assert_eq!(t.hand_size(P0), 1, "the Heron's own ability");
            are(t, &[(wurm, (6, 4)), (b.theirs, (3, 3))]);
            // (`mutate` queues its own answer last.)
            aim(t, c);
            aim(t, wurm);
            mutate(t, "Dreamtail Heron", "Island", 4, c, true);
            t.clear_answers();
            offers(
                t,
                &[obj(wurm), obj(b.theirs)],
                &[obj(b.mine), obj(c), obj(b.ring), obj(rock)],
            );
            is(t, c, (3, 4), &[K::Flying]);
            are(t, &[(wurm, (4, 2)), (b.theirs, (3, 3))]);
            assert_eq!(t.hand_size(P0), 2);
            over(t, wurm, (6, 4), &[]);
        }),
        // "Whenever this artifact or another artifact you control enters, up to one target
        // creature you control gets +1/+0 and gains haste until end of turn. Then transform this
        // artifact if you control four or more artifacts."
        ("Dowsing Device // Geode Grotto", |t, n| {
            cr!("603.6a", "115.6", "608.2b", "608.2c", "701.27a");
            let b = board(t);
            aim(t, b.mine);
            let c = enters(t, P0, n, 1);
            offers_n(t, (0, 1), &[obj(b.mine)], &[obj(b.theirs), obj(b.ring)]);
            is(t, b.mine, (3, 2), &[K::Haste]);
            enters(t, P1, "Memnite", 0);
            let ox = enters(t, P0, "Pillarfield Ox", 0);
            t.answer_targets(P0, &[]);
            let m = enters(t, P0, "Memnite", 1);
            offers_n(
                t,
                (0, 1),
                &[obj(b.mine), obj(ox), obj(m)],
                &[obj(b.theirs), obj(b.ring)],
            );
            is(t, m, (1, 1), &[]);
            is(t, b.mine, (3, 2), &[K::Haste]);
            assert!(t.obj_now(c).is(CardType::Artifact), "three artifacts");
            over(t, b.mine, (2, 2), &[]);
            // The fourth artifact, with a target that's gone: nothing happens.
            my_next(t);
            aim(t, m);
            let g = t.enter(P0, "Bottle Gnomes");
            stacked(t, 1, "a fourth artifact");
            let g = t.g.current(g);
            moves(t, m, Zone::Exile);
            t.battlefield(P0, "Memnite");
            t.resolve_all();
            assert!(t.obj_now(c).is(CardType::Artifact), "didn't resolve");
            // Exactly four; no target chosen: it transforms.
            moves(t, b.ring, Zone::Exile);
            t.answer_targets(P0, &[]);
            enters(t, P0, "Memnite", 1);
            is(t, g, (1, 3), &[]);
            let now = t.obj_now(c);
            assert_eq!(now.chars.name.as_str(), "Geode Grotto");
            assert!(now.is(CardType::Land) && !now.is(CardType::Artifact));
            enters(t, P0, "Memnite", 0);
        }),
        // "Whenever Alex Wilder or another creature you control enters, if you cast it from
        // anywhere other than your hand, it gets +2/+0 and gains haste until end of turn.
        // Escape—{2}{R}, Exile three other cards from your graveyard."
        ("Alex Wilder, Runaway", |t, n| {
            cr!("603.4", "603.6a", "702.138a");
            let s = cast_n(t, P0, n, &[], 0);
            let first = arrives(t, s, 0);
            is(t, first, (1, 3), &[]);
            moves(t, first, Zone::Exile);
            // Put onto the battlefield, from nowhere.
            let c = enters(t, P0, n, 0);
            moves(t, c, Zone::Exile);
            let card = t.graveyard(P0, n);
            for _ in 0..3 {
                t.graveyard(P0, "Forest");
            }
            t.lands(P0, "Mountain", 3);
            let s = cast_card_as(t, P0, card, CastMethod::Keyword(K::Escape), &[], 0);
            let c = arrives(t, s, 1);
            is(t, c, (3, 3), &[K::Haste]);
            assert_eq!(t.graveyard_size(P0), 0);
            // Others: from your hand; not cast; from exile; from your graveyard.
            let s = cast_n(t, P0, "Grizzly Bears", &[], 0);
            let bears = arrives(t, s, 0);
            is(t, bears, (2, 2), &[]);
            let z = enters(t, P0, "Walking Corpse", 0);
            is(t, z, (2, 2), &[]);
            let e = impulse(t, "Hill Giant");
            let s = cast_card_as(t, P0, e, CastMethod::Normal, &[], 0);
            let giant = arrives(t, s, 1);
            is(t, giant, (5, 3), &[K::Haste]);
            is(t, bears, (2, 2), &[]);
            is(t, c, (3, 3), &[K::Haste]);
            let g = t.graveyard(P0, "Gravecrawler");
            t.lands(P0, "Swamp", 1);
            let s = cast_card_as(t, P0, g, CastMethod::Normal, &[], 0);
            let crawler = arrives(t, s, 1);
            is(t, crawler, (4, 1), &[K::Haste]);
            // A noncreature permanent cast from exile.
            let e = impulse(t, "Sol Ring");
            let s = cast_card_as(t, P0, e, CastMethod::Normal, &[], 0);
            arrives(t, s, 0);
            over(t, c, (1, 3), &[]);
            is(t, giant, (3, 3), &[]);
            // An opponent's creature, cast from their graveyard.
            next_main(t, P1);
            t.battlefield(P1, "Walking Corpse");
            let g = t.graveyard(P1, "Gravecrawler");
            t.lands(P1, "Swamp", 1);
            let s = cast_card_as(t, P1, g, CastMethod::Normal, &[], 0);
            let theirs = arrives(t, s, 0);
            is(t, theirs, (2, 1), &[]);
        }),
        // "First strike. Whenever this creature or another creature you control enters, target
        // creature gets +2/+0 until end of turn."
        ("Fallaji Vanguard", |t, n| {
            cr!("603.6a", "115.1d");
            let b = board(t);
            aim(t, b.theirs);
            let c = enters(t, P0, n, 1);
            offers(
                t,
                &[obj(b.theirs), obj(b.mine), obj(c)],
                &[obj(b.ring), pl(P1)],
            );
            are(t, &[(b.theirs, (5, 3)), (b.mine, (2, 2))]);
            is(t, c, (2, 3), &[K::FirstStrike]);
            enters(t, P1, "Memnite", 0);
            enters(t, P0, "Golden Egg", 1);
            aim(t, c);
            let m = enters(t, P0, "Memnite", 1);
            is(t, c, (4, 3), &[K::FirstStrike]);
            are(t, &[(m, (1, 1)), (b.theirs, (5, 3))]);
            over(t, c, (2, 3), &[K::FirstStrike]);
            is(t, b.theirs, (3, 3), &[]);
        }),
        // "Constellation — Whenever this creature or another enchantment you control enters,
        // creatures your opponents control get -1/-1 until end of turn."
        ("Doomwake Giant", |t, n| {
            cr!("207.2c", "603.6a", "608.3b", "611.2c", "704.5f");
            ruling!(
                "Doomwake Giant",
                "Enchantments with other card types, such as enchantment creatures, will also cause constellation abilities to trigger."
            );
            ruling!(
                "Doomwake Giant",
                "An Aura spell without bestow that has an illegal target when it tries to resolve won't resolve and will be put into its owner's graveyard."
            );
            ruling!(
                "Doomwake Giant",
                "It will revert to being an enchantment creature and resolve, entering the battlefield and triggering constellation abilities."
            );
            *t = TestGame::new(3);
            let b = board(t);
            let wurm = t.battlefield(P2, "Craw Wurm");
            let brute = t.battlefield(P2, "Memnite");
            let land = t.battlefield(P2, "Mishra's Factory");
            let c = enters(t, P0, n, 1);
            are(
                t,
                &[
                    (b.theirs, (2, 2)),
                    (wurm, (5, 3)),
                    (b.mine, (2, 2)),
                    (c, (4, 6)),
                ],
            );
            assert!(!t.on_battlefield(brute));
            wakes_unchanged(t, land);
            // An opponent's enchantment; a creature that isn't one.
            enters(t, P1, "Glorious Anthem", 0);
            let late = enters(t, P1, "Pillarfield Ox", 0);
            enters(t, P0, "Pillarfield Ox", 0);
            are(t, &[(late, (3, 5)), (b.theirs, (3, 3))]);
            over(t, wurm, (6, 4), &[]);
            my_next(t);
            let s = enters(t, P0, "Nyxborn Shieldmate", 1);
            are(t, &[(s, (1, 2)), (wurm, (5, 3)), (late, (2, 4))]);
            // An Aura that resolves; one whose target is gone; one with bestow whose target is
            // gone.
            let s = cast_n(t, P0, "Pacifism", &[obj(wurm)], 0);
            arrives(t, s, 1);
            is(t, wurm, (4, 2), &[]);
            let s = cast_n(t, P0, "Pacifism", &[obj(b.theirs)], 0);
            away(t, b.theirs);
            arrives(t, s, 0);
            assert!(t.in_graveyard(P0, "Pacifism"));
            is(t, wurm, (4, 2), &[]);
            let card = t.hand(P0, "Nyxborn Shieldmate");
            t.lands(P0, "Plains", 3);
            let target = obj(b.mine);
            let s = cast_card_as(t, P0, card, CastMethod::Keyword(K::Bestow), &[target], 0);
            away(t, b.mine);
            let s = arrives(t, s, 1);
            are(t, &[(s, (1, 2)), (wurm, (3, 1))]);
        }),
    ]);
}

/// Texts that name "until end of turn" once for two changes: compiled as lasting for good
/// for one of them until `verified-gap-4` (found with Moku, Meandering Drummer).
#[test]
fn a_duration_named_once_is_that_of_both_changes() {
    cr!("611.2a", "514.2", "613.4c");
    cases(&[
        // "Whenever Agrus Kos attacks, attacking red creatures get +2/+0 and attacking white
        // creatures get +0/+2 until end of turn."
        ("Agrus Kos, Wojek Veteran", |t, n| {
            let c = t.battlefield(P0, n);
            let red = t.battlefield(P0, "Hill Giant");
            let white = t.battlefield(P0, "Pillarfield Ox");
            let home = t.battlefield(P0, "Hill Giant");
            let idle = t.battlefield(P0, "Pillarfield Ox");
            let green = t.battlefield(P0, "Grizzly Bears");
            attacks(t, &[c, red, white, green], 1);
            are(
                t,
                &[
                    (c, (5, 5)),
                    (red, (5, 3)),
                    (white, (2, 6)),
                    (green, (2, 2)),
                    (home, (3, 3)),
                    (idle, (2, 4)),
                ],
            );
            over(t, c, (3, 3), &[]);
            are(t, &[(red, (3, 3)), (white, (2, 4))]);
        }),
        // "When this creature dies, target creature an opponent controls gets -1/-1 until end of
        // turn. That creature gets -4/-4 instead if you control a creature named Bogbrew Witch."
        ("Festering Newt", |t, n| {
            cr!("614.1a", "608.2c");
            let b = board(t);
            let wurm = t.battlefield(P1, "Ancient Brontodon");
            let p1s = t.battlefield(P1, "Bogbrew Witch");
            let rock = t.battlefield(P1, "Sol Ring");
            let dies = |t: &mut TestGame, pt: (i32, i32)| {
                let c = t.battlefield(P0, n);
                let other = t.battlefield(P0, "Memnite");
                dying(t, other, 0);
                aim(t, wurm);
                t.g.destroy(c, None);
                stacked(t, 1, "it died");
                offers(
                    t,
                    &[obj(wurm), obj(p1s), obj(b.theirs)],
                    &[obj(b.mine), obj(b.ring), obj(rock)],
                );
                t.resolve_all();
                is(t, wurm, pt, &[]);
                over(t, wurm, (9, 9), &[]);
                my_next(t);
            };
            dies(t, (8, 8));
            let witch = t.battlefield(P0, "Bogbrew Witch");
            dies(t, (5, 5));
            // It keeps its name, but isn't a creature any more.
            let moon = t.battlefield(P0, "Imprisoned in the Moon");
            attach(t, moon, witch);
            assert!(!t.obj_now(witch).is_creature());
            dies(t, (8, 8));
        }),
    ]);
}
