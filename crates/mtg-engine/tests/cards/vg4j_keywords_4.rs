//! Structure-coverage tests (item `verified-gap-4`): triggered abilities that grant keywords
//! (or control, or attacking despite defender) whenever a creature attacks, a land, an
//! artifact, an enchantment or a Villain enters, an artifact spell is cast or a card is put
//! into a graveyard, each alone keeping a round-trip card from being verified.

use super::vg4j_common::*;

/// P1's `who` attacks P0 alone in P1's next turn: nothing of P0's triggers.
fn p1s_attack(t: &mut TestGame, who: ObjectId) {
    p1_attacks_quietly(t, who);
    next_main(t, P0);
}

#[test]
fn a_creature_attacks_and_gains_keywords() {
    cr!("508.3a", "603.2", "611.2a", "514.2");
    cases(&[
        // "Flying, trample. Whenever a Dragon you control attacks, it gains double strike until
        // end of turn."
        ("Atarka, World Render", |t, n| {
            cr!("702.4b", "603.2c");
            set_life(t, P1, 40);
            let a = t.battlefield(P0, n);
            let d = t.battlefield(P0, "Shivan Dragon");
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Shivan Dragon");
            attack_as(t, &[(a, pl(P1)), (d, pl(P1)), (b, pl(P1))], 2);
            t.resolve_all();
            assert_eq!(
                [a, d, b, theirs].map(|x| kw(t, x, K::DoubleStrike)),
                [true, true, false, false]
            );
            end_combat(t);
            assert_eq!(lives(t), [20, 16], "6 and 5 twice, 2 once");
            wear_off(
                t,
                &[
                    (a, (6, 4), (6, 4), &[K::DoubleStrike]),
                    (d, (5, 5), (5, 5), &[K::DoubleStrike]),
                ],
            );
            p1s_attack(t, theirs);
            attack_as(t, &[(b, pl(P1))], 0);
        }),
        // "Whenever a Samurai or Warrior you control attacks alone, it gains lifelink until end
        // of turn."
        ("Selfless Samurai", |t, n| {
            cr!("506.5", "702.15b");
            let s = t.battlefield(P0, n);
            let w = t.battlefield(P0, "Goblin Piker");
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Goblin Piker");
            attack_as(t, &[(s, pl(P1))], 1);
            t.resolve_all();
            assert!(!kw(t, w, K::Lifelink));
            end_combat(t);
            assert_eq!(lives(t), [22, 18], "a Samurai");
            wears_off(t, s, (2, 2), (2, 2), &[K::Lifelink]);
            next_main(t, P0);
            let r = t.battlefield(P0, "Devoted Retainer");
            attack_as(t, &[(r, pl(P1))], 1);
            t.resolve_all();
            assert!(!kw(t, s, K::Lifelink));
            end_combat(t);
            assert_eq!(lives(t), [23, 17], "another Samurai");
            wears_off(t, r, (1, 1), (1, 1), &[K::Lifelink]);
            next_main(t, P0);
            attack_as(t, &[(w, pl(P1))], 1);
            t.resolve_all();
            assert!(!kw(t, s, K::Lifelink));
            end_combat(t);
            assert_eq!(lives(t), [25, 15], "a Warrior");
            wears_off(t, w, (2, 1), (2, 1), &[K::Lifelink]);
            next_main(t, P0);
            attack_as(t, &[(b, pl(P1))], 0);
            next_main(t, P0);
            attack_as(t, &[(s, pl(P1)), (w, pl(P1))], 0);
            next_main(t, P0);
            attack_as(t, &[(s, pl(P1)), (b, pl(P1))], 0);
            p1s_attack(t, theirs);
        }),
        // "Whenever a Vehicle you control attacks, choose one — • That Vehicle gains first
        // strike until end of turn. • Untap this creature."
        ("Kitsune Ace", |t, n| {
            cr!("700.2b", "702.7b", "701.26b");
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let v = t.battlefield(P0, "Sky Skiff");
            let other = t.battlefield(P0, "Smuggler's Copter");
            let hawk = t.battlefield(P1, "Air Elemental");
            crew(t, v, &[c]);
            mode(t, 0);
            attack_as(t, &[(v, pl(P1)), (b, pl(P1))], 1);
            assert_eq!(mode_choices(t), [vec![0, 1]]);
            t.resolve_all();
            assert!(tapped(t, c), "only the first mode");
            assert_eq!(
                [v, other, b, c].map(|x| kw(t, x, K::FirstStrike)),
                [true, false, false, false]
            );
            // Its 2 damage comes first: with 2 more, the 4/4 dies before it deals damage.
            t.g.deal_damage(b, obj(hawk), 2, false);
            block_n(t, &[(hawk, v)], 0);
            end_combat(t);
            assert!(!t.on_battlefield(hawk) && t.on_battlefield(v));
            t.advance_to(P0, Step::End);
            assert!(kw(t, v, K::FirstStrike));
            t.advance_to(P1, Step::Upkeep);
            assert!(!kw(t, v, K::FirstStrike), "until end of turn");
            next_main(t, P0);
            crew(t, v, &[c]);
            assert!(tapped(t, c));
            mode(t, 1);
            attack_as(t, &[(v, pl(P1))], 1);
            t.resolve_all();
            assert!(!tapped(t, c) && tapped(t, v), "untapped");
            assert!(!kw(t, v, K::FirstStrike));
            // Not a Vehicle; not P0's.
            next_main(t, P0);
            attack_as(t, &[(c, pl(P1))], 0);
            next_main(t, P1);
            let theirs = t.battlefield(P1, "Sky Skiff");
            let pilot = t.battlefield(P1, "Grizzly Bears");
            tap_for(t, P1, theirs, "Crew", &[pilot]).expect("crewing");
            attack_as(t, &[(theirs, pl(P0))], 0);
        }),
        // "Deathtouch. Whenever a creature you control attacks alone, it gains first strike and
        // menace until end of turn."
        ("Black Widow, Double Agent", |t, n| {
            cr!("506.5", "702.7b", "702.111b");
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let one = t.battlefield(P1, "Memnite");
            let two = t.battlefield(P1, "Suntail Hawk");
            attack_as(t, &[(b, pl(P1))], 1);
            t.resolve_all();
            for k in [K::FirstStrike, K::Menace] {
                assert_eq!([b, c].map(|x| kw(t, x, k)), [true, false], "{k:?}");
            }
            assert!(!legal_block(t, &[(one, b)]) && legal_block(t, &[(one, b), (two, b)]));
            t.answer(P0, DecisionKind::Damage, Answer::Numbers(vec![1, 1]));
            block_n(t, &[(one, b), (two, b)], 0);
            end_combat(t);
            t.clear_answers();
            // They would have dealt it 2 damage.
            assert_eq!([one, two].map(|x| t.on_battlefield(x)), [false, false]);
            assert_eq!(damage(t, b), 0, "first strike");
            wears_off(t, b, (2, 2), (2, 2), &[K::FirstStrike, K::Menace]);
            // Itself; not alone; P1's.
            next_main(t, P0);
            attacks(t, &[c], 1);
            assert!(kw(t, c, K::FirstStrike) && kw(t, c, K::Menace));
            next_main(t, P0);
            attack_as(t, &[(b, pl(P1)), (c, pl(P1))], 0);
            let theirs = t.battlefield(P1, "Hill Giant");
            p1s_attack(t, theirs);
        }),
        // "Whenever a creature you control attacks alone, it gains indestructible until end of
        // turn."
        ("Peggy Carter, Secret Agent", |t, n| {
            cr!("506.5", "702.12b");
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let wurm = t.battlefield(P1, "Craw Wurm");
            attack_as(t, &[(b, pl(P1))], 1);
            t.resolve_all();
            assert_eq!([b, c].map(|x| kw(t, x, K::Indestructible)), [true, false]);
            block_n(t, &[(wurm, b)], 0);
            end_combat(t);
            assert!(t.on_battlefield(b), "it survived the Wurm");
            assert_eq!((damage(t, b), damage(t, wurm)), (6, 2));
            wears_off(t, b, (2, 2), (2, 2), &[K::Indestructible]);
            next_main(t, P0);
            attacks(t, &[c], 1);
            assert!(kw(t, c, K::Indestructible) && !kw(t, b, K::Indestructible));
            next_main(t, P0);
            attack_as(t, &[(b, pl(P1)), (c, pl(P1))], 0);
            p1s_attack(t, wurm);
        }),
        // "Trample, indestructible. Whenever another creature you control attacks, it gains
        // trample and indestructible until end of turn."
        ("Stonehoof Chieftain", |t, n| {
            cr!("702.19b", "702.12b", "603.2c");
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let g = t.battlefield(P0, "Hill Giant");
            let home = t.battlefield(P0, "Forest Bear");
            let one = t.battlefield(P1, "Memnite");
            let wurm = t.battlefield(P1, "Craw Wurm");
            attack_as(t, &[(b, pl(P1)), (g, pl(P1))], 2);
            t.resolve_all();
            for k in [K::Trample, K::Indestructible] {
                assert_eq!(
                    [b, g, home, wurm].map(|x| kw(t, x, k)),
                    [true, true, false, false],
                    "{k:?}"
                );
            }
            t.answer(P0, DecisionKind::Damage, Answer::Numbers(vec![1, 1]));
            block_n(t, &[(one, b), (wurm, g)], 0);
            end_combat(t);
            t.clear_answers();
            assert_eq!(lives(t), [20, 19], "trample");
            assert!(!t.on_battlefield(one));
            assert_eq!((t.on_battlefield(g), damage(t, g)), (true, 6));
            wear_off(
                t,
                &[
                    (b, (2, 2), (2, 2), &[K::Trample, K::Indestructible]),
                    (g, (3, 3), (3, 3), &[K::Trample, K::Indestructible]),
                ],
            );
            // Itself; P1's.
            next_main(t, P0);
            attack_as(t, &[(c, pl(P1))], 0);
            p1s_attack(t, wurm);
        }),
    ]);
}

/// "Landfall — Whenever a land you control enters, ...": `n` is on P0's battlefield and its
/// ability has triggered (and resolved) once, for a land Rampant Growth put onto the
/// battlefield; not for P1's land, a nonland permanent, or a permanent that became a land.
fn landfall(t: &mut TestGame, n: &str) -> ObjectId {
    let c = t.battlefield(P0, n);
    enters(t, P1, "Forest", 0);
    let m = enters(t, P0, "Memnite", 0);
    // "Enchanted permanent is a colorless Forest land."
    casts(t, P0, "Song of the Dryads", &[obj(m)], 0);
    assert!(t.obj(m).is(CardType::Land), "it became a land");
    let f = t.library_top(P0, "Forest");
    t.answer_choose(P0, &[obj(f)]);
    cast_n(t, P0, "Rampant Growth", &[], 0);
    t.resolve();
    assert!(t.on_battlefield(f));
    stacked(t, 1, "a land entered");
    t.resolve_all();
    c
}

/// P0 plays a Forest from their hand; exactly one ability triggers and resolves.
fn plays_a_land(t: &mut TestGame) {
    let f = t.hand(P0, "Forest");
    t.play_land(P0, f).expect("a land to play");
    stacked(t, 1, "a land was played");
    t.resolve_all();
}

#[test]
fn a_land_enters_and_it_gains_a_keyword() {
    cr!("603.6a", "603.2", "611.2a", "514.2");
    cases(&[
        // "Defender. Landfall — Whenever a land you control enters, this creature can attack
        // this turn as though it didn't have defender."
        ("Skyclave Squid", |t, n| {
            cr!("702.3b", "508.1c", "609.4");
            let other = t.battlefield(P0, "Wall of Stone");
            let blank = t.battlefield(P0, n);
            assert!(!legal_attack(t, &[(blank, pl(P1))]));
            vanish(t, blank);
            ruling!(
                "Skyclave Squid",
                "A landfall ability doesn't trigger if a permanent already on the battlefield becomes a land."
            );
            let c = landfall(t, n);
            assert!(kw(t, c, K::Defender), "it still has defender");
            assert!(legal_attack(t, &[(c, pl(P1))]));
            assert!(!legal_attack(t, &[(other, pl(P1))]));
            swing(t, P1, &[c]);
            assert_eq!(lives(t), [20, 17]);
            next_main(t, P0);
            assert!(!legal_attack(t, &[(c, pl(P1))]), "only that turn");
            plays_a_land(t);
            assert!(legal_attack(t, &[(c, pl(P1))]));
        }),
        // "Haste. Landfall — Whenever a land you control enters, this creature gains battle cry
        // until end of turn. (Whenever this creature attacks, each other attacking creature
        // gets +1/+0 until end of turn. Each instance of battle cry triggers separately.)"
        ("Reckless Pyrosurfer", |t, n| {
            cr!("702.91a", "702.91b");
            let b = t.battlefield(P0, "Grizzly Bears");
            let g = t.battlefield(P0, "Hill Giant");
            let home = t.battlefield(P0, "Forest Bear");
            ruling!(
                "Reckless Pyrosurfer",
                "It triggers whenever you play a land, as well as whenever a spell or ability puts a land onto the battlefield under your control."
            );
            let c = landfall(t, n);
            attack_as(t, &[(c, pl(P1)), (b, pl(P1)), (g, pl(P1))], 1);
            t.resolve_all();
            assert_eq!(pts(t, [c, b, g, home]), [(2, 2), (3, 2), (4, 3), (2, 2)]);
            end_combat(t);
            assert_eq!(lives(t), [20, 11]);
            wear_off(
                t,
                &[
                    (c, (2, 2), (2, 2), &[K::BattleCry]),
                    (b, (3, 2), (2, 2), &[]),
                ],
            );
            // Two lands: two instances.
            next_main(t, P0);
            plays_a_land(t);
            enters(t, P0, "Forest", 1);
            attack_as(t, &[(c, pl(P1)), (b, pl(P1))], 2);
            t.resolve_all();
            assert_eq!(pts(t, [c, b]), [(2, 2), (4, 2)]);
            next_main(t, P0);
            attack_as(t, &[(c, pl(P1)), (b, pl(P1))], 0);
        }),
        // "Landfall — Whenever a land you control enters, this creature gains first strike until
        // end of turn."
        ("Belligerent Whiptail", |t, n| {
            cr!("702.7b");
            ruling!(
                "Belligerent Whiptail",
                "A landfall ability triggers whenever a land you control enters for any reason."
            );
            let b = t.battlefield(P0, "Grizzly Bears");
            let c = landfall(t, n);
            assert!(!kw(t, b, K::FirstStrike));
            let giant = t.battlefield(P1, "Hill Giant");
            assert_eq!(clash(t, c, giant), (true, false));
            wears_off(t, c, (4, 2), (4, 2), &[K::FirstStrike]);
            next_main(t, P0);
            plays_a_land(t);
            assert!(kw(t, c, K::FirstStrike));
        }),
        // "Landfall — Whenever a land you control enters, this creature gains indestructible
        // until end of turn."
        ("Dreadwurm", |t, n| {
            cr!("702.12b");
            ruling!(
                "Dreadwurm",
                "Whenever a land you control enters, each landfall ability of the permanents you control will trigger."
            );
            let b = t.battlefield(P0, "Grizzly Bears");
            let c = landfall(t, n);
            assert!(!kw(t, b, K::Indestructible));
            cant_be_destroyed(t, c);
            wears_off(t, c, (5, 4), (5, 4), &[K::Indestructible]);
            next_main(t, P0);
            let second = t.battlefield(P0, n);
            enters(t, P0, "Forest", 2);
            assert!(kw(t, c, K::Indestructible) && kw(t, second, K::Indestructible));
            t.advance_to(P1, Step::Upkeep);
            dying(t, c, 0);
        }),
        // "Landfall — Whenever a land you control enters, this creature gains vigilance until
        // end of turn."
        ("Snapping Creeper", |t, n| {
            cr!("702.20b");
            ruling!(
                "Snapping Creeper",
                "A landfall ability doesn't trigger if a permanent already on the battlefield becomes a land."
            );
            let b = t.battlefield(P0, "Grizzly Bears");
            let c = landfall(t, n);
            swing(t, P1, &[c, b]);
            assert_eq!([c, b].map(|x| tapped(t, x)), [false, true]);
            wears_off(t, c, (2, 3), (2, 3), &[K::Vigilance]);
            next_main(t, P0);
            plays_a_land(t);
            assert!(kw(t, c, K::Vigilance));
            next_main(t, P0);
            swing(t, P1, &[c]);
            assert!(tapped(t, c), "it's over");
        }),
    ]);
}

#[test]
fn an_artifact_enters_and_a_creature_gains_a_keyword() {
    cr!("603.6a", "603.2", "611.2a", "514.2");
    cases(&[
        // "Whenever an artifact you control enters, target creature gains flying until end of
        // turn."
        ("Thopter Architect", |t, n| {
            cr!("603.3d", "115.1d", "702.9b");
            let c = enters(t, P0, n, 0);
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Hill Giant");
            enters(t, P1, "Sol Ring", 0);
            enters(t, P0, "Glorious Anthem", 0);
            aim(t, b);
            enters(t, P0, "Sol Ring", 1);
            only_targets(t, &[c, b, theirs]);
            assert_eq!(
                [b, c, theirs].map(|x| kw(t, x, K::Flying)),
                [true, false, false]
            );
            assert!(!could_block(t, b, theirs));
            wears_off(t, b, (3, 3), (3, 3), &[K::Flying]);
            // A token.
            next_main(t, P0);
            aim(t, theirs);
            cast_n(t, P0, "Strike It Rich", &[], 0);
            t.resolve();
            stacked(t, 1, "a Treasure entered");
            t.resolve_all();
            assert!(kw(t, theirs, K::Flying) && !kw(t, b, K::Flying));
        }),
        // "Deathtouch. Hyperphase Threshers — Whenever an artifact you control enters, this
        // creature gains first strike until end of turn."
        ("Skorpekh Destroyer", |t, n| {
            cr!("702.7b");
            // It's an artifact itself.
            let c = enters(t, P0, n, 1);
            assert!(kw(t, c, K::FirstStrike), "its own entering");
            wears_off(t, c, (4, 2), (4, 2), &[K::FirstStrike]);
            next_main(t, P0);
            enters(t, P1, "Sol Ring", 0);
            let b = enters(t, P0, "Grizzly Bears", 0);
            assert!(!kw(t, c, K::FirstStrike));
            enters(t, P0, "Sol Ring", 1);
            assert!(kw(t, c, K::FirstStrike) && !kw(t, b, K::FirstStrike));
            let wurm = t.battlefield(P1, "Craw Wurm");
            assert_eq!(clash(t, c, wurm), (true, false));
            assert_eq!(damage(t, c), 0);
        }),
        // "Whenever an artifact you control enters, this creature gains flying until end of
        // turn."
        ("Weldfast Wingsmith", |t, n| {
            cr!("702.9b");
            let c = enters(t, P0, n, 0);
            enters(t, P1, "Sol Ring", 0);
            let b = enters(t, P0, "Grizzly Bears", 0);
            let giant = t.battlefield(P1, "Hill Giant");
            assert!(!kw(t, c, K::Flying));
            enters(t, P0, "Sol Ring", 1);
            assert!(!kw(t, b, K::Flying));
            wears_off(t, c, (3, 3), (3, 3), &[K::Flying]);
            next_main(t, P0);
            enters(t, P0, "Memnite", 1);
            assert!(!could_block(t, c, giant));
            next_main(t, P0);
            assert!(could_block(t, c, giant), "it's over");
        }),
    ]);
}

const ROOM: &str = "Dazzling Theater // Prop Room";

/// "Eerie — Whenever an enchantment you control enters and whenever you fully unlock a Room,
/// ...": `n` is on the battlefield, and `check` is asked whether the ability has resolved this
/// turn after each qualifying event, in a turn of its own, and after the near misses.
fn eerie(t: &mut TestGame, n: &str, check: fn(&mut TestGame, ObjectId) -> bool) -> ObjectId {
    let e = enters(t, P0, n, 0);
    next_main(t, P0);
    enters(t, P0, "Sol Ring", 0);
    enters(t, P1, "Glorious Anthem", 0);
    assert!(!check(t, e), "an artifact, an opponent's enchantment");
    enters(t, P0, "Ghostly Prison", 1);
    assert!(check(t, e), "an enchantment");
    next_main(t, P0);
    assert!(!check(t, e), "that turn only");
    // A Room not cast enters with both doors locked.
    let r = enters(t, P0, ROOM, 1);
    next_main(t, P0);
    unlock_n(t, P0, r, 1, "Plains", 0);
    assert!(!check(t, e), "one of its doors");
    unlock_n(t, P0, r, 0, "Plains", 1);
    assert!(check(t, e), "fully unlocked");
    next_main(t, P1);
    let r = enters(t, P1, ROOM, 0);
    unlock_n(t, P1, r, 0, "Plains", 0);
    unlock_n(t, P1, r, 1, "Plains", 0);
    assert!(!check(t, e), "an opponent's Room");
    next_main(t, P0);
    e
}

/// `n` and two enchantments enter at the same time, in a new game: exactly two abilities
/// trigger, and resolve.
fn eerie_together(n: &str) -> (TestGame, ObjectId) {
    let mut t = TestGame::new(2);
    let names = ["Ghostly Prison", n, "Spidersilk Armor"];
    let cs: Vec<Entity> = names.iter().map(|x| obj(t.graveyard(P0, x))).collect();
    t.answer_choose(P0, &cs);
    cast_n(&mut t, P0, "Eerie Ultimatum", &[], 0);
    t.resolve();
    stacked(&mut t, 2, "two enchantments entered with it");
    t.resolve_all();
    let e = t.named_on_battlefield(n)[0];
    (t, e)
}

#[test]
fn an_enchantment_enters_or_a_room_is_unlocked() {
    cr!("603.6a", "603.2", "611.2a", "514.2");
    cases(&[
        // "Defender. Eerie — Whenever an enchantment you control enters and whenever you fully
        // unlock a Room, this creature can attack this turn as though it didn't have defender."
        ("Stalked Researcher", |t, n| {
            cr!("709.5i", "702.3b", "609.4");
            ruling!(
                "Stalked Researcher",
                "An ability that triggers \"whenever you fully unlock a Room\" triggers when a door becomes unlocked and the other door of that Room is already unlocked"
            );
            let e = eerie(t, n, |t, e| legal_attack(t, &[(e, pl(P1))]));
            let wall = t.battlefield(P0, "Wall of Stone");
            enters(t, P0, "Glorious Anthem", 1);
            assert!(kw(t, e, K::Defender) && !legal_attack(t, &[(wall, pl(P1))]));
            swing(t, P1, &[e]);
            assert_eq!(lives(t), [20, 16], "4/4 with the Anthem");
            ruling!(
                "Stalked Researcher",
                "If a permanent with an eerie ability enters at the same time as one or more enchantments, its ability will trigger for each of those enchantments."
            );
            eerie_together(n);
        }),
        // "Eerie — Whenever an enchantment you control enters and whenever you fully unlock a
        // Room, this creature gains lifelink until end of turn."
        ("Cult Healer", |t, n| {
            cr!("709.5i", "702.15b", "702.15f");
            ruling!(
                "Cult Healer",
                "An ability that triggers \"whenever you fully unlock a Room\" triggers when a door becomes unlocked and the other door of that Room is already unlocked"
            );
            let e = eerie(t, n, |t, e| kw(t, e, K::Lifelink));
            let b = t.battlefield(P0, "Grizzly Bears");
            enters(t, P0, "Ghostly Prison", 1);
            swing(t, P1, &[e, b]);
            assert_eq!(lives(t), [23, 15]);
            wears_off(t, e, (3, 3), (3, 3), &[K::Lifelink]);
            ruling!(
                "Cult Healer",
                "If a permanent with an eerie ability enters at the same time as one or more enchantments, its ability will trigger for each of those enchantments."
            );
            let (mut t, e) = eerie_together(n);
            ruling!(
                "Cult Healer",
                "Multiple instances of lifelink on the same creature are redundant."
            );
            t.g.objects[e.0 as usize].summoning_sick = false;
            swing(&mut t, P1, &[e]);
            assert_eq!(lives(&t), [23, 17]);
        }),
        // "Defender. Whenever an enchantment you control enters, this creature can attack this
        // turn as though it didn't have defender."
        ("Steelclad Spirit", |t, n| {
            cr!("702.3b", "609.4");
            let c = enters(t, P0, n, 0);
            next_main(t, P0);
            enters(t, P1, "Glorious Anthem", 0);
            enters(t, P0, "Sol Ring", 0);
            assert!(!legal_attack(t, &[(c, pl(P1))]));
            enters(t, P0, "Ghostly Prison", 1);
            let wall = t.battlefield(P0, "Wall of Stone");
            assert!(kw(t, c, K::Defender) && !legal_attack(t, &[(wall, pl(P1))]));
            swing(t, P1, &[c]);
            assert_eq!(lives(t), [20, 17]);
            next_main(t, P0);
            assert!(!legal_attack(t, &[(c, pl(P1))]), "only that turn");
        }),
    ]);
}

#[test]
fn control_passes_whenever_something_happens() {
    cr!("603.2", "611.2a", "613.1b", "110.2");
    cases(&[
        // "Whenever a player casts an artifact spell, that player gains control of this
        // creature. (This effect lasts indefinitely.)"
        ("Drooling Ogre", |_, n| {
            cr!("601.2i");
            let mut t = TestGame::new(3);
            let c = t.battlefield(P0, n);
            next_main(&mut t, P1);
            cast_n(&mut t, P1, "Mind Stone", &[], 1);
            t.resolve();
            assert_eq!((whose(&t, c), t.stack_len()), (P1, 1), "before the spell");
            t.resolve_all();
            // An artifact creature spell; not other spells, nor an artifact not cast.
            next_main(&mut t, P2);
            casts(&mut t, P2, "Memnite", &[], 1);
            assert_eq!(whose(&t, c), P2);
            next_main(&mut t, P0);
            casts(&mut t, P0, "Grizzly Bears", &[], 0);
            casts(&mut t, P1, "Shock", &[pl(P0)], 0);
            enters(&mut t, P0, "Mind Stone", 0);
            next_main(&mut t, P2);
            next_main(&mut t, P0);
            assert_eq!(whose(&t, c), P2, "indefinitely");
            next_main(&mut t, P2);
            casts(&mut t, P2, "Mind Stone", &[], 1);
            assert_eq!(whose(&t, c), P2, "its controller casts one");
            swing(&mut t, P1, &[c]);
            assert_eq!(t.life(P1), 17);
            next_main(&mut t, P0);
            casts(&mut t, P0, "Mind Stone", &[], 1);
            assert_eq!((whose(&t, c), t.obj(c).owner), (P0, P0));
        }),
        // "Whenever another card is put into your graveyard from anywhere, target opponent
        // gains control of this enchantment." "At the beginning of your end step, sacrifice
        // this enchantment and you lose 8 life."
        ("Measure of Wickedness", |_, n| {
            cr!("115.1d", "701.21a", "111.1");
            let mut t = TestGame::new(3);
            let s = soldiers(&mut t, P0);
            let m = t.battlefield(P0, n);
            dying(&mut t, s[0], 0);
            let theirs = t.battlefield(P1, "Grizzly Bears");
            dying(&mut t, theirs, 0);
            let own = t.battlefield(P0, "Grizzly Bears");
            goes(&mut t, own, Zone::Exile, 0);
            // From the battlefield.
            let own = t.battlefield(P0, "Grizzly Bears");
            t.answer_targets(P0, &[pl(P2)]);
            dying(&mut t, own, 1);
            assert!(exactly(&last_targets(&t), &[pl(P1), pl(P2)]));
            assert_eq!(whose(&t, m), P2);
            // Its controller's graveyard now: from the library, P2's.
            let own = t.library_top(P0, "Forest");
            goes(&mut t, own, Zone::Graveyard(P0), 0);
            let twos = t.library_top(P2, "Forest");
            t.answer_targets(P2, &[pl(P0)]);
            goes(&mut t, twos, Zone::Graveyard(P2), 1);
            let offered = target_choices(&t, P2).pop().unwrap();
            assert!(exactly(&offered, &[pl(P0), pl(P1)]));
            assert_eq!(whose(&t, m), P0);
            // From the stack.
            cast_n(&mut t, P0, "Shock", &[pl(P1)], 0);
            t.answer_targets(P0, &[pl(P1)]);
            t.resolve();
            stacked(&mut t, 1, "the Shock resolved");
            t.resolve_all();
            assert_eq!(whose(&t, m), P1);
            next_main(&mut t, P1);
            assert_eq!(whose(&t, m), P1, "it has no duration");
            // From the hand, in response to the ability of P1's end step.
            trigger_at(&mut t, P1, Step::End, 1);
            let c = t.hand(P1, "Forest");
            t.g.discard(P1, c, None);
            t.answer_targets(P1, &[pl(P2)]);
            stacked(&mut t, 2, "a discarded card");
            t.resolve();
            assert_eq!((whose(&t, m), t.stack_len()), (P2, 1));
            ruling!(
                "Measure of Wickedness",
                "If Measure of Wickedness is under a different player’s control as its at-end-of-turn ability resolves, however, Measure of Wickedness stays on the battlefield."
            );
            t.resolve_all();
            assert!(t.on_battlefield(m));
            assert_eq!(lives(&t), [20, 10, 20], "Shock and 8 life");
            // It goes to its owner's graveyard, not its controller's.
            trigger_at(&mut t, P2, Step::End, 1);
            t.resolve_all();
            assert_eq!(
                (t.zone(m), lives(&t)),
                (Zone::Graveyard(P0), vec![20, 10, 12])
            );
            // "Another": its own going to its controller's graveyard.
            let mut t = TestGame::new(3);
            let m = t.battlefield(P0, n);
            trigger_at(&mut t, P0, Step::End, 1);
            t.resolve();
            assert_eq!(t.zone(m), Zone::Graveyard(P0));
            stacked(&mut t, 0, "its own going there");
            assert_eq!(lives(&t), [12, 20, 20]);
        }),
    ]);
}

#[test]
fn another_villain_enters_and_may_connive_once_each_turn() {
    cr!("603.6a", "603.2h", "603.5", "701.50a");
    cases(&[
        // "Whenever another Villain you control enters, you may have it connive. Do this only
        // once each turn. (Draw a card, then discard a card. If you discarded a nonland card,
        // put a +1/+1 counter on that creature.)"
        ("Baron Strucker, HYDRA Overlord", |t, n| {
            let villain = "Powerful Broker";
            let c = enters(t, P0, n, 0);
            enters(t, P0, "Grizzly Bears", 0);
            enters(t, P1, villain, 0);
            let wurm = t.hand(P0, "Craw Wurm");
            let (h, l) = (t.hand_size(P0), t.library_size(P0));
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[obj(wurm)]);
            let a = enters(t, P0, villain, 1);
            assert!(t.in_graveyard(P0, "Craw Wurm"));
            assert_eq!((t.hand_size(P0), t.library_size(P0)), (h, l - 1));
            assert_eq!(ns(t, [a, c]), [1, 0], "the entering one connived");
            assert_eq!(t.pt(a), (4, 4));
            // Once each turn.
            enters(t, P0, villain, 0);
            // Another turn, P1's. Declined, it may still be done that turn.
            next_main(t, P1);
            let l = t.library_size(P0);
            t.answer_yes(P0, false);
            let b = enters(t, P0, villain, 1);
            assert_eq!((asked_yes(t, P0), t.library_size(P0)), (2, l));
            let land = t.hand(P0, "Forest");
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[obj(land)]);
            let d = enters(t, P0, villain, 1);
            assert_eq!((asked_yes(t, P0), t.library_size(P0)), (3, l - 1));
            assert!(t.in_graveyard(P0, "Forest"));
            assert_eq!(ns(t, [a, b, c, d]), [1, 0, 0, 0], "a land card: no counter");
            enters(t, P0, villain, 0);
        }),
    ]);
}
