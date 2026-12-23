//! Structure-coverage tests (item `verified-gap-4`): abilities that trigger when the creature
//! (or Vehicle) attacks — with others, alone, a battle, unblocked, or while a condition holds —
//! and change its own power and toughness, or that of every attacking creature, until end of
//! turn. Each case checks exactly what changes and what doesn't, that it's over in the next
//! turn, and gives every qualifier and condition a near miss.

use super::vg3_common::*;
use super::vg4i_common::*;
use mtg_engine::*;

#[test]
fn pumps_when_it_attacks_with_others_alone_or_a_battle() {
    cr!("508.1m", "508.3a", "603.2", "611.2a", "514.2", "613.4c");
    cases(&[
        // "First strike. Battalion — Whenever General Thunderbolt Ross and at least two other
        // creatures attack, attacking creatures get +1/+0 until end of turn."
        ("General Thunderbolt Ross", |t, n| {
            cr!("207.2c", "611.2c");
            set_life(t, P1, 50);
            let c = t.battlefield(P0, n);
            let b = board(t);
            let ox = t.battlefield(P0, "Pillarfield Ox");
            let home = t.battlefield(P0, "Craw Wurm");
            attack_n(t, &[c, b.mine], 0);
            my_next(t);
            attack_n(t, &[b.mine, ox, home], 0);
            my_next(t);
            attacks(t, &[c, b.mine, ox], 1);
            is(t, c, (2, 1), &[K::FirstStrike]);
            are(
                t,
                &[
                    (b.mine, (3, 2)),
                    (ox, (3, 4)),
                    (home, (6, 4)),
                    (b.theirs, (3, 3)),
                ],
            );
            // They keep it when they don't attack any more.
            let life = t.life(P1);
            end_combat(t);
            assert_eq!(t.life(P1), life - 8);
            are(t, &[(b.mine, (3, 2)), (ox, (3, 4)), (home, (6, 4))]);
            over(t, c, (1, 1), &[K::FirstStrike]);
            are(t, &[(b.mine, (2, 2)), (ox, (2, 4))]);
        }),
        // "Battalion — Whenever this creature and at least two other creatures attack, this
        // creature gets +1/+1 until end of turn. Untap it."
        ("Nav Squad Commandos", |t, n| {
            cr!("207.2c", "701.26b");
            ruling!(
                "Nav Squad Commandos",
                "The three attacking creatures don't have to be attacking the same player, planeswalker, or battle."
            );
            ruling!(
                "Nav Squad Commandos",
                "it doesn't matter how many creatures are still attacking when that ability resolves."
            );
            *t = TestGame::new(3);
            let c = t.battlefield(P0, n);
            let b = board(t);
            let ox = t.battlefield(P0, "Pillarfield Ox");
            let walker = t.battlefield(P1, "Ajani Goldmane");
            attack_n(t, &[c, b.mine], 0);
            my_next(t);
            let other = t.battlefield(P0, "Hill Giant");
            attack_n(t, &[other, b.mine, ox], 0);
            my_next(t);
            charge(t, &[(c, pl(P1)), (b.mine, pl(P2)), (ox, obj(walker))], 1);
            assert!(tapped(t, c));
            moves(t, b.mine, Zone::Exile);
            t.resolve_all();
            is(t, c, (4, 6), &[]);
            assert!(!tapped(t, c) && t.g.is_attacking(c), "untapped");
            assert!(tapped(t, ox));
            is(t, ox, (2, 4), &[]);
            over(t, c, (3, 5), &[]);
        }),
        // "Battalion — Whenever this creature and at least two other creatures attack, this
        // creature gets +2/+0 until end of turn."
        ("Warmind Infantry", |t, n| {
            cr!("207.2c");
            ruling!(
                "Warmind Infantry",
                "The three attacking creatures don't have to be attacking the same player, planeswalker, or battle."
            );
            *t = TestGame::new(3);
            let c = t.battlefield(P0, n);
            let b = board(t);
            let ox = t.battlefield(P0, "Pillarfield Ox");
            let other = t.battlefield(P0, "Hill Giant");
            attack_n(t, &[c, ox], 0);
            my_next(t);
            attack_n(t, &[b.mine, ox, other], 0);
            my_next(t);
            charge(t, &[(c, pl(P2)), (b.mine, pl(P1)), (ox, pl(P1))], 1);
            t.resolve_all();
            are(t, &[(c, (4, 3)), (b.mine, (2, 2)), (ox, (2, 4))]);
            over(t, c, (2, 3), &[]);
            // Four attackers: once.
            my_next(t);
            attacks(t, &[c, b.mine, ox, other], 1);
            is(t, c, (4, 3), &[]);
        }),
        // "Trample. Whenever this creature attacks a battle, it gets +1/+1 until end of turn."
        ("Thrashing Frontliner", |t, n| {
            cr!("310.5");
            let c = t.battlefield(P0, n);
            let b = board(t);
            let walker = t.battlefield(P1, "Ajani Goldmane");
            t.answer_choose(P0, &[pl(P1)]);
            let siege = etb(t, P0, "Invasion of Segovia");
            t.clear_answers();
            charge(t, &[(c, pl(P1)), (b.mine, obj(siege))], 0);
            end_combat(t);
            my_next(t);
            charge(t, &[(c, obj(walker))], 0);
            my_next(t);
            charge(t, &[(c, obj(siege)), (b.mine, obj(siege))], 1);
            t.resolve_all();
            is(t, c, (3, 3), &[K::Trample]);
            is(t, b.mine, (2, 2), &[]);
            over(t, c, (2, 2), &[K::Trample]);
        }),
        // "Unbreakable Skin — Whenever Luke Cage attacks alone, he gets +2/+0 and gains
        // indestructible until end of turn."
        ("Luke Cage, Power Man", |t, n| {
            cr!("506.5", "702.12b");
            let c = t.battlefield(P0, n);
            let b = board(t);
            attack_n(t, &[c, b.mine], 0);
            my_next(t);
            attack_n(t, &[b.mine], 0);
            my_next(t);
            attacks(t, &[c], 1);
            is(t, c, (4, 5), &[K::Indestructible]);
            is(t, b.mine, (2, 2), &[]);
            t.g.destroy(c, None);
            assert!(t.on_battlefield(c), "indestructible");
            over(t, c, (2, 5), &[]);
        }),
        // "Skulk. Whenever this creature attacks and isn't blocked, it gets +X/+0 until end of
        // turn, where X is the number of attacking artifact creatures."
        ("Cybermat", |t, n| {
            cr!("506.4", "509.3g", "608.2h");
            let c = t.battlefield(P0, n);
            let b = board(t);
            let art = t.battlefield(P0, "Memnite");
            let home = t.battlefield(P0, "Bottle Gnomes");
            let thopter = t.battlefield(P1, "Wall of Stone");
            // Blocked.
            attack_n(t, &[c, art], 0);
            blocks_n(t, &[(thopter, c)], 0);
            my_next(t);
            // Another creature is blocked, and still attacks.
            attack_n(t, &[c, art, b.mine], 0);
            blocks_n(t, &[(thopter, b.mine)], 1);
            t.resolve_all();
            is(t, c, (4, 1), &[K::Skulk]);
            are(t, &[(art, (1, 1)), (home, (1, 3)), (b.mine, (2, 2))]);
            let life = t.life(P1);
            end_combat(t);
            assert_eq!(t.life(P1), life - 5, "4 and the Memnite's 1");
            over(t, c, (2, 1), &[K::Skulk]);
            // Alone.
            my_next(t);
            attack_n(t, &[c], 0);
            blocks_n(t, &[], 1);
            t.resolve_all();
            is(t, c, (3, 1), &[K::Skulk]);
            // P1 gains control of it first ("That creature gains haste until end of turn"), so
            // it's removed from combat: X is 0.
            my_next(t);
            attack_n(t, &[c], 0);
            blocks_n(t, &[], 1);
            cast_n(t, P1, "Ray of Command", &[obj(c)], 0);
            t.resolve_all();
            is(t, c, (2, 1), &[K::Skulk, K::Haste]);
        }),
    ]);
}

#[test]
fn pumps_when_it_attacks_or_blocks() {
    cr!("508.3a", "509.3a", "608.2h", "611.2a", "514.2", "613.4c");
    cases(&[
        // "Trample. Whenever this Vehicle attacks or blocks, it gets +1/+1 until end of turn for
        // each Spider you control. Crew 2."
        ("Spider-Mobile", |t, n| {
            cr!("301.7a", "702.122a");
            let c = t.battlefield(P0, n);
            let b = board(t);
            let s1 = t.battlefield(P0, "Giant Spider");
            let s2 = t.battlefield(P0, "Spider-Man, Web-Slinger");
            t.battlefield(P1, "Giant Spider");
            crew(t, c, &[s1]);
            is(t, c, (3, 3), &[K::Trample]);
            attacks(t, &[c], 1);
            is(t, c, (5, 5), &[K::Trample]);
            is(t, s2, (3, 3), &[]);
            // The number is counted once, as the ability resolves.
            t.battlefield(P0, "Giant Spider");
            is(t, c, (5, 5), &[K::Trample]);
            next_turn(t);
            next_main(t, P1);
            attack_n(t, &[b.theirs], 0);
            crew(t, c, &[b.mine]);
            is(t, c, (3, 3), &[K::Trample]);
            blocks_n(t, &[(c, b.theirs)], 1);
            t.resolve_all();
            is(t, c, (6, 6), &[K::Trample]);
            my_next(t);
            assert!(!t.obj_now(c).is_creature());
            crew(t, c, &[b.mine]);
            is(t, c, (3, 3), &[K::Trample]);
            // Another creature attacks, and another one blocks.
            attack_n(t, &[s2], 0);
            next_main(t, P1);
            let giant = t.battlefield(P1, "Hill Giant");
            attack_n(t, &[giant], 0);
            blocks_n(t, &[(s1, giant)], 0);
        }),
        // "Whenever this creature attacks or blocks, it gets +X/+X until end of turn, where X is
        // the greatest power and/or toughness among other creatures you control."
        ("Freelance Muscle", |t, n| {
            set_life(t, P1, 50);
            let c = t.battlefield(P0, n);
            let theirs = t.battlefield(P1, "Ancient Brontodon");
            attacks(t, &[c], 1);
            is(t, c, (4, 4), &[]);
            my_next(t);
            // The greatest is a toughness (an 0/8 among a 6/4); a 7/11 isn't a creature.
            let wall = t.battlefield(P0, "Wall of Stone");
            let wurm = t.battlefield(P0, "Craw Wurm");
            t.battlefield(P0, "Consulate Dreadnought");
            attacks(t, &[c], 1);
            is(t, c, (12, 12), &[]);
            is(t, wall, (0, 8), &[K::Defender]);
            over(t, c, (4, 4), &[]);
            next_main(t, P1);
            attack_n(t, &[theirs], 0);
            // The greatest is a power now.
            moves(t, wall, Zone::Exile);
            blocks_n(t, &[(c, theirs)], 1);
            t.resolve_all();
            is(t, c, (10, 10), &[]);
            is(t, theirs, (9, 9), &[]);
            // Another creature attacks, and another one blocks.
            my_next(t);
            attack_n(t, &[wurm], 0);
            next_main(t, P1);
            let giant = t.battlefield(P1, "Hill Giant");
            let blocker = t.battlefield(P0, "Craw Wurm");
            attack_n(t, &[giant], 0);
            blocks_n(t, &[(blocker, giant)], 0);
        }),
    ]);
}

/// "Whenever this creature attacks while saddled, it gets ... until end of turn." `with` is a
/// creature of exactly the power the saddle cost needs.
fn mount(t: &mut TestGame, n: &str, with: &str, was: ((i32, i32), &[K]), now: ((i32, i32), &[K])) {
    let c = t.battlefield(P0, n);
    let b = board(t);
    let rider = t.battlefield(P0, with);
    let v = t.battlefield(P0, n);
    is(t, c, was.0, was.1);
    // Not saddled, though another Mount is.
    saddle(t, v, &[rider]);
    attack_n(t, &[c], 0);
    is(t, c, was.0, was.1);
    my_next(t);
    assert!(!mtg_engine::kw::saddle::is_saddled(&t.g, v));
    saddle(t, c, &[rider]);
    attack_n(t, &[c, b.mine], 1);
    is(t, c, was.0, was.1);
    t.resolve_all();
    is(t, c, now.0, now.1);
    is(t, v, was.0, was.1);
    is(t, b.mine, (2, 2), &[]);
    over(t, c, was.0, was.1);
    // Saddled only until end of turn.
    my_next(t);
    attack_n(t, &[c], 0);
}

#[test]
fn pumps_when_it_attacks_while_something_is_true() {
    cr!("508.1m", "508.3a", "603.2", "611.2a", "514.2", "613.4c");
    cases(&[
        // "Deathtouch. Whenever this creature attacks while saddled, it gets +0/+3 until end of
        // turn. Saddle 2."
        ("Venomsac Lagac", |t, n| {
            cr!("702.171a", "702.171b");
            ruling!(
                "Venomsac Lagac",
                "will trigger only if that creature was saddled when it was declared as an attacker."
            );
            mount(
                t,
                n,
                "Pillarfield Ox",
                ((2, 1), &[K::Deathtouch]),
                ((2, 4), &[K::Deathtouch]),
            );
        }),
        // "Vigilance. Whenever this creature attacks while saddled, it gets +1/+2 and gains
        // flying until end of turn. Saddle 3."
        ("Brightfield Glider", |t, n| {
            cr!("702.171a", "702.171b");
            ruling!(
                "Brightfield Glider",
                "will trigger only if that creature was saddled when it was declared as an attacker."
            );
            mount(
                t,
                n,
                "Hill Giant",
                ((1, 1), &[K::Vigilance]),
                ((2, 3), &[K::Vigilance, K::Flying]),
            );
        }),
        // "Whenever this creature attacks while saddled, it gets +1/+2 and gains menace until
        // end of turn. Saddle 2."
        ("Quilled Charger", |t, n| {
            cr!("702.171a", "702.171b", "702.111b");
            ruling!(
                "Quilled Charger",
                "will trigger only if that creature was saddled when it was declared as an attacker."
            );
            mount(
                t,
                n,
                "Pillarfield Ox",
                ((4, 3), &[]),
                ((5, 5), &[K::Menace]),
            );
            // One creature can't block it.
            my_next(t);
            let c = t.named_on_battlefield(n)[0];
            let ox = t.named_on_battlefield("Pillarfield Ox")[0];
            let theirs = t.named_on_battlefield("Hill Giant")[0];
            saddle(t, c, &[ox]);
            attacks(t, &[c], 1);
            block(t, P1, &[(theirs, c)]);
            t.advance_to(P0, Step::DeclareBlockers);
            assert!(!t.g.is_blocking(theirs));
        }),
        // "Vigilance. Whenever this creature attacks while saddled, it gets +2/+2 until end of
        // turn. Saddle 1."
        ("Alacrian Jaguar", |t, n| {
            cr!("702.171a", "702.171b");
            ruling!(
                "Alacrian Jaguar",
                "will trigger only if that creature was saddled when it was declared as an attacker."
            );
            mount(
                t,
                n,
                "Memnite",
                ((4, 4), &[K::Vigilance]),
                ((6, 6), &[K::Vigilance]),
            );
        }),
        // "Delirium — Whenever this creature attacks while there are four or more card types
        // among cards in your graveyard, it gets +2/+0 and gains menace until end of turn."
        ("Hand That Feeds", |t, n| {
            cr!("207.2c");
            let c = t.battlefield(P0, n);
            let b = board(t);
            // Four cards with three types (artifact, creature, instant); lands and a sorcery in
            // an opponent's graveyard.
            for x in ["Memnite", "Grizzly Bears", "Shock", "Opt"] {
                t.graveyard(P0, x);
            }
            t.graveyard(P1, "Forest");
            t.graveyard(P1, "Divination");
            attack_n(t, &[c], 0);
            my_next(t);
            let f = t.graveyard(P0, "Forest");
            attack_n(t, &[b.mine], 0);
            my_next(t);
            attack_n(t, &[c, b.mine], 1);
            // Not an intervening "if": it was true as the creature attacked.
            moves(t, f, Zone::Exile);
            is(t, c, (4, 2), &[K::Menace]);
            is(t, b.mine, (2, 2), &[]);
            over(t, c, (2, 2), &[]);
        }),
        // "Whenever Moon-Boy attacks while you control a Dinosaur, Moon-Boy gets +1/+1 until end
        // of turn."
        ("Moon-Boy, Dino Rider", |t, n| {
            let c = t.battlefield(P0, n);
            let b = board(t);
            t.battlefield(P1, "Ancient Brontodon");
            attack_n(t, &[c], 0);
            my_next(t);
            let dino = t.battlefield(P0, "Colossal Dreadmaw");
            attack_n(t, &[dino, b.mine], 0);
            my_next(t);
            attack_n(t, &[c, dino], 1);
            moves(t, dino, Zone::Exile);
            are(t, &[(c, (3, 3)), (b.mine, (2, 2))]);
            over(t, c, (2, 2), &[]);
        }),
        // "Whenever Kyoshi Warrior Exemplars attacks, if you control eight or more lands,
        // creatures you control get +2/+2 until end of turn."
        ("Kyoshi Warrior Exemplars", |t, n| {
            cr!("603.4", "611.2c");
            let c = t.battlefield(P0, n);
            let b = board(t);
            let ls = t.lands(P0, "Forest", 6);
            let factory = t.battlefield(P0, "Mishra's Factory");
            t.lands(P1, "Forest", 8);
            attack_n(t, &[c], 0);
            my_next(t);
            t.battlefield(P0, "Darksteel Citadel");
            attack_n(t, &[b.mine], 0);
            my_next(t);
            attacks(t, &[c], 1);
            are(t, &[(c, (6, 5)), (b.mine, (4, 4)), (b.theirs, (3, 3))]);
            let later = t.battlefield(P0, "Hill Giant");
            is(t, later, (3, 3), &[]);
            wakes_unchanged(t, factory);
            over(t, c, (4, 3), &[]);
            is(t, b.mine, (2, 2), &[]);
            // Seven as it resolves.
            my_next(t);
            attack_n(t, &[c], 1);
            moves(t, ls[0], Zone::Exile);
            t.resolve_all();
            are(t, &[(c, (4, 3)), (b.mine, (2, 2))]);
        }),
        // "Flying. Whenever this creature attacks, if you control three or more tokens, this
        // creature gets +2/+0 and gains first strike until end of turn."
        ("Sanctuary Raptor", |t, n| {
            cr!("603.4");
            let c = t.battlefield(P0, n);
            let toks = makes_tokens(t, P0, "Raise the Alarm");
            makes_tokens(t, P1, "Raise the Alarm");
            t.battlefield(P0, "Grizzly Bears");
            attack_n(t, &[c], 0);
            my_next(t);
            makes_tokens(t, P0, "Raise the Alarm");
            attack_n(t, &[toks[0]], 0);
            my_next(t);
            attacks(t, &[c], 1);
            is(t, c, (4, 1), &[K::Flying, K::FirstStrike]);
            is(t, toks[0], (1, 1), &[]);
            over(t, c, (2, 1), &[K::Flying]);
            // Two tokens as it resolves (three as it attacked).
            my_next(t);
            moves(t, toks[0], Zone::Exile);
            attack_n(t, &[c], 1);
            moves(t, toks[1], Zone::Exile);
            t.resolve_all();
            is(t, c, (2, 1), &[K::Flying]);
        }),
    ]);
}

#[test]
fn pumps_itself_when_it_attacks() {
    cr!("508.1m", "508.3a", "603.2", "611.2a", "514.2", "613.4c");
    cases(&[
        // "Whenever this Vehicle attacks, it gets +1/+1 and gains trample until end of turn.
        // Crew 2."
        ("Renegade Freighter", |t, n| {
            cr!("301.7a", "702.122a");
            ruling!(
                "Renegade Freighter",
                "If it becomes a creature (most likely through its crew ability), it will have that power and toughness."
            );
            ruling!(
                "Renegade Freighter",
                "You may activate a crew ability of a Vehicle even if it's already an artifact creature."
            );
            let c = t.battlefield(P0, n);
            let b = board(t);
            let ox = t.battlefield(P0, "Pillarfield Ox");
            crew(t, c, &[b.mine]);
            is(t, c, (4, 3), &[]);
            attack_n(t, &[ox], 0);
            my_next(t);
            assert!(!t.obj_now(c).is_creature());
            crew(t, c, &[b.mine]);
            attacks(t, &[c], 1);
            is(t, c, (5, 4), &[K::Trample]);
            // Crewed again: nothing about it changes.
            crew(t, c, &[ox]);
            is(t, c, (5, 4), &[K::Trample]);
            my_next(t);
            crew(t, c, &[b.mine]);
            is(t, c, (4, 3), &[]);
        }),
        // "Whenever this creature attacks, it gets +1/+1 until end of turn. If you control four
        // or more creatures, it gets +2/+2 and gains indestructible until end of turn instead."
        ("Slimy Piper", |t, n| {
            cr!("608.2c", "614.1a");
            let c = t.battlefield(P0, n);
            let b = board(t);
            t.battlefield(P0, "Pillarfield Ox");
            t.battlefield(P1, "Hill Giant");
            attacks(t, &[c], 1);
            is(t, c, (3, 2), &[]);
            over(t, c, (2, 1), &[]);
            my_next(t);
            t.battlefield(P0, "Memnite");
            attacks(t, &[c], 1);
            is(t, c, (4, 3), &[K::Indestructible]);
            is(t, b.mine, (2, 2), &[]);
            over(t, c, (2, 1), &[]);
            my_next(t);
            attack_n(t, &[b.mine], 0);
        }),
        // "Defender, reach, vigilance, trample. This creature can attack players who attacked
        // you during their last turn as though it didn't have defender. Whenever this creature
        // attacks, it gets +3/+3 and gains indestructible until end of turn."
        ("Weathered Sentinels", |t, n| {
            cr!("702.3b");
            const KS: [K; 4] = [K::Defender, K::Reach, K::Vigilance, K::Trample];
            *t = TestGame::new(3);
            let c = t.battlefield(P0, n);
            let b = board(t);
            t.advance_to(P0, Step::BeginningOfCombat);
            assert!(!legal_attack(t, &[(c, pl(P1))]) && !legal_attack(t, &[(c, pl(P2))]));
            next_main(t, P1);
            charge(t, &[(b.theirs, pl(P0))], 0);
            next_main(t, P0);
            t.advance_to(P0, Step::BeginningOfCombat);
            assert!(!legal_attack(t, &[(c, pl(P2))]), "P2 didn't attack you");
            charge(t, &[(c, pl(P1)), (b.mine, pl(P2))], 1);
            t.resolve_all();
            is(
                t,
                c,
                (5, 8),
                &[
                    K::Defender,
                    K::Reach,
                    K::Vigilance,
                    K::Trample,
                    K::Indestructible,
                ],
            );
            is(t, b.mine, (2, 2), &[]);
            over(t, c, (2, 5), &KS);
        }),
        // "First strike, trample, haste. Whenever this creature attacks, it gets +X/+0 until end
        // of turn, where X is the number of creatures you control."
        ("Life of the Party", |t, n| {
            cr!("608.2h");
            const KS: [K; 3] = [K::FirstStrike, K::Trample, K::Haste];
            let c = t.battlefield(P0, n);
            let b = board(t);
            let ox = t.battlefield(P0, "Pillarfield Ox");
            t.battlefield(P0, "Smuggler's Copter");
            is(t, c, (0, 1), &KS);
            attack_n(t, &[c, b.mine], 1);
            // Counted as it resolves, and only once.
            let m = t.battlefield(P0, "Memnite");
            t.resolve_all();
            is(t, c, (4, 1), &KS);
            moves(t, ox, Zone::Exile);
            is(t, c, (4, 1), &KS);
            is(t, b.mine, (2, 2), &[]);
            over(t, c, (0, 1), &KS);
            my_next(t);
            attack_n(t, &[b.mine], 0);
            // P1 gains control of it first, and P0 has no creature left: X is 0.
            my_next(t);
            attack_n(t, &[c], 1);
            vanish(t, b.mine);
            vanish(t, m);
            cast_n(t, P1, "Ray of Command", &[obj(c)], 0);
            t.resolve_all();
            is(t, c, (0, 1), &KS);
        }),
        // "Whenever this creature attacks, it gets +X/+X until end of turn, where X is the number
        // of Clerics on the battlefield."
        ("Vile Deacon", |t, n| {
            cr!("608.2h", "109.2");
            let c = t.battlefield(P0, n);
            let b = board(t);
            let clerics = [P0, P1, P1].map(|p| t.battlefield(p, "Benevolent Bodyguard"));
            t.graveyard(P0, "Benevolent Bodyguard");
            t.hand(P0, "Benevolent Bodyguard");
            attacks(t, &[c, b.mine], 1);
            are(t, &[(c, (6, 6)), (b.mine, (2, 2))]);
            over(t, c, (2, 2), &[]);
            my_next(t);
            attack_n(t, &[b.mine], 0);
            // "Target creature becomes that type until end of turn": alone, and no Cleric any
            // more, so X is 0.
            my_next(t);
            for x in clerics {
                vanish(t, x);
            }
            let i = t.battlefield(P0, "Imagecrafter");
            attack_n(t, &[c], 1);
            t.answer(
                P0,
                DecisionKind::Option,
                Answer::Index(creature_type("Elf")),
            );
            act(t, P0, i, "becomes that type", &[obj(c)]).expect("in response");
            t.resolve_all();
            is(t, c, (2, 2), &[]);
        }),
        // "Whenever Imaryll attacks, it gets +X/+X until end of turn, where X is the number of
        // other Elves you control."
        ("Imaryll, Elfhame Elite", |t, n| {
            cr!("608.2h");
            let c = t.battlefield(P0, n);
            let b = board(t);
            let e = t.battlefield(P0, "Llanowar Elves");
            let e2 = t.battlefield(P0, "Elvish Warrior");
            t.battlefield(P1, "Elvish Warrior");
            // An Elf that isn't a creature counts too.
            let e3 = t.battlefield(P0, "Prowess of the Fair");
            attacks(t, &[c, b.mine], 1);
            are(t, &[(c, (6, 6)), (b.mine, (2, 2)), (e, (1, 1))]);
            over(t, c, (3, 3), &[]);
            my_next(t);
            attack_n(t, &[e], 0);
            // No other Elves: X is 0.
            my_next(t);
            for x in [e, e2, e3] {
                moves(t, x, Zone::Exile);
            }
            attacks(t, &[c], 1);
            is(t, c, (3, 3), &[]);
        }),
        // "Sneak Attack — Whenever this creature attacks, roll a d20. 1—9 | This creature gains
        // deathtouch until end of turn. 10—19 | It gets +1/+0 and gains deathtouch until end of
        // turn. 20 | It gets +3/+0 and gains first strike and deathtouch until end of turn."
        ("Lightfoot Rogue", |t, n| {
            cr!("706.2", "706.3a");
            ruling!(
                "Lightfoot Rogue",
                "Players do not get the chance to respond to the ability after knowing the result of the roll."
            );
            set_life(t, P1, 50);
            let c = t.battlefield(P0, n);
            let b = board(t);
            for (roll, p, ks) in [
                (1, 2, &[K::Deathtouch][..]),
                (9, 2, &[K::Deathtouch]),
                (10, 3, &[K::Deathtouch]),
                (19, 3, &[K::Deathtouch]),
                (20, 5, &[K::Deathtouch, K::FirstStrike]),
            ] {
                t.g.dice.loaded.push_back(roll);
                attack_n(t, &[c, b.mine], 1);
                assert_eq!(t.g.dice.loaded.len(), 1, "rolled as it resolves");
                t.resolve();
                assert_eq!((t.g.dice.loaded.len(), t.stack_len()), (0, 0));
                assert_eq!(die_rolls(t), [(P0, 20)]);
                is(t, c, (p, 1), ks);
                is(t, b.mine, (2, 2), &[]);
                over(t, c, (2, 1), &[]);
                my_next(t);
            }
            attack_n(t, &[b.mine], 0);
        }),
        // "Whenever this creature attacks, you may have it get +4/+0 until end of turn. If you
        // do, sacrifice it at the beginning of the next end step."
        ("Attack-in-the-Box", |t, n| {
            cr!("603.5", "603.7", "701.21a");
            let c = t.battlefield(P0, n);
            let b = board(t);
            t.answer_yes(P0, false);
            attacks(t, &[c], 1);
            assert_eq!(asked_yes(t, P0), 1);
            is(t, c, (2, 4), &[]);
            trigger_at(t, P0, Step::End, 0);
            my_next(t);
            attack_n(t, &[b.mine], 0);
            my_next(t);
            t.answer_yes(P0, true);
            attacks(t, &[c, b.mine], 1);
            are(t, &[(c, (6, 4)), (b.mine, (2, 2))]);
            end_combat(t);
            assert!(t.on_battlefield(c));
            trigger_at(t, P0, Step::End, 1);
            is(t, c, (6, 4), &[]);
            t.resolve_all();
            assert!(t.in_graveyard(P0, n));
            assert!(t.on_battlefield(b.mine));
            // The +4/+0 is over in the next turn, had it been kept: another one, whose sacrifice
            // is countered.
            let c = t.battlefield(P0, n);
            my_next(t);
            t.answer_yes(P0, true);
            attacks(t, &[c], 1);
            trigger_at(t, P0, Step::End, 1);
            clear_stack(t);
            over(t, c, (2, 4), &[]);
            trigger_at(t, P1, Step::End, 0);
            // Under P1's control by then, it can't be sacrificed.
            my_next(t);
            t.answer_yes(P0, true);
            attacks(t, &[c], 1);
            // ("Untap target creature an opponent controls and gain control of it until end of
            // turn. That creature gains haste until end of turn.")
            casts(t, P1, "Ray of Command", &[obj(c)], 0);
            trigger_at(t, P0, Step::End, 1);
            t.resolve_all();
            is(t, c, (6, 4), &[K::Haste]);
            assert_eq!(t.obj_now(c).controller, P1);
        }),
    ]);
}

#[test]
fn pumps_itself_for_a_payment_when_it_attacks() {
    cr!("508.3a", "118.12", "603.5", "611.2a", "514.2", "613.4c");
    cases(&[
        // "When this creature enters, you get {E}{E}. Whenever this creature attacks, you may pay
        // {E}. If you do, it gets +1/+1 and gains trample until end of turn."
        ("Voltaic Brawler", |t, n| {
            cr!("107.14");
            ruling!(
                "Voltaic Brawler",
                "You can't pay that amount multiple times to multiply the effect."
            );
            ruling!(
                "Voltaic Brawler",
                "You can't pay more energy counters than you have."
            );
            let c = etb(t, P0, n);
            assert_eq!(energy(t), 2);
            tempt_p1(t);
            let b = board(t);
            my_next(t);
            t.answer_yes(P0, true);
            attacks(t, &[c, b.mine], 1);
            assert_eq!((energy(t), asked_yes(t, P0)), (1, 1));
            is(t, c, (4, 3), &[K::Trample]);
            is(t, b.mine, (2, 2), &[]);
            over(t, c, (3, 2), &[]);
            my_next(t);
            t.answer_yes(P0, false);
            attacks(t, &[c], 1);
            assert_eq!((energy(t), asked_yes(t, P0)), (1, 2));
            is(t, c, (3, 2), &[]);
            my_next(t);
            attack_n(t, &[b.mine], 0);
            // No energy left to pay with.
            my_next(t);
            t.g.player_mut(P0).counters.remove("energy");
            t.answer_yes(P0, true);
            attacks(t, &[c], 1);
            is(t, c, (3, 2), &[]);
            p1_unasked(t);
        }),
        // "Trample. When this creature enters, you get {E}{E}. Whenever this creature attacks,
        // you may pay {E}{E}. If you do, it gets +2/+2 until end of turn."
        ("Riparian Tiger", |t, n| {
            cr!("107.14");
            ruling!(
                "Riparian Tiger",
                "You can't pay more energy counters than you have."
            );
            let c = etb(t, P0, n);
            let b = board(t);
            assert_eq!(energy(t), 2);
            tempt_p1(t);
            my_next(t);
            t.answer_yes(P0, false);
            attacks(t, &[c], 1);
            assert_eq!((energy(t), asked_yes(t, P0)), (2, 1));
            is(t, c, (4, 4), &[K::Trample]);
            my_next(t);
            t.answer_yes(P0, true);
            attacks(t, &[c, b.mine], 1);
            assert_eq!(energy(t), 0);
            is(t, c, (6, 6), &[K::Trample]);
            is(t, b.mine, (2, 2), &[]);
            over(t, c, (4, 4), &[K::Trample]);
            my_next(t);
            attack_n(t, &[b.mine], 0);
            // One {E} isn't enough.
            my_next(t);
            t.g.player_mut(P0).counters.insert("energy".into(), 1);
            t.answer_yes(P0, true);
            attacks(t, &[c], 1);
            assert_eq!(energy(t), 1);
            is(t, c, (4, 4), &[K::Trample]);
            p1_unasked(t);
        }),
        // "Whenever this creature attacks, you may tap another untapped Citizen you control. If
        // you do, this creature gets +1/+0 and gains lifelink until end of turn."
        ("Civil Servant", |t, n| {
            cr!("701.26a");
            let c = t.battlefield(P0, n);
            // Vigilance: the attacking Citizen itself is untapped.
            t.battlefield(P0, "Serra's Blessing");
            let b = board(t);
            let z1 = t.battlefield(P0, "Brokers Initiate");
            let z2 = t.battlefield(P0, "Dwarven Provisioner");
            let used = t.battlefield(P0, "Brokers Initiate");
            let theirs = t.battlefield(P1, "Brokers Initiate");
            tap(t, used);
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[obj(z2)]);
            attacks(t, &[c, b.mine], 1);
            offered_choice(
                t,
                &[obj(z1), obj(z2)],
                &[obj(c), obj(used), obj(theirs), obj(b.mine), obj(b.ring)],
            );
            assert!(tapped(t, z2) && !tapped(t, z1) && !tapped(t, c));
            is(t, c, (3, 3), &[K::Vigilance, K::Lifelink]);
            is(t, b.mine, (2, 2), &[K::Vigilance]);
            over(t, c, (2, 3), &[K::Vigilance]);
            my_next(t);
            t.clear_answers();
            let asked = asked_yes(t, P0);
            t.answer_yes(P0, false);
            attacks(t, &[c], 1);
            assert_eq!(asked_yes(t, P0), asked + 1);
            assert!(!tapped(t, z1) && !tapped(t, z2));
            is(t, c, (2, 3), &[K::Vigilance]);
            assert_eq!(asked_yes(t, P1), 0, "nor is P1 asked to tap a Citizen");
            my_next(t);
            attack_n(t, &[z2], 0);
            // No other untapped Citizen.
            my_next(t);
            for z in [z1, z2, used] {
                tap(t, z);
            }
            t.answer_yes(P0, true);
            attacks(t, &[c], 1);
            is(t, c, (2, 3), &[K::Vigilance]);
        }),
    ]);
}
