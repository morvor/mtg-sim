//! Structure-coverage tests (item `verified-gap-4`): triggered abilities that create
//! tokens when combat damage is dealt to a player, and "whenever this enters or attacks",
//! each alone keeping a round-trip card from being verified. Each case provokes its
//! trigger, checks exactly what is created (count, types, colors, power and toughness,
//! keywords, abilities), and provokes a near miss for every qualifier of the trigger.

use super::vg4b_common::*;

/// "Whenever this creature deals combat damage to a player, ...": what doesn't trigger it
/// (in a new game): another creature's combat damage to a player, its own combat damage
/// to a planeswalker, and its own noncombat damage to a player.
fn near_misses(place: impl Fn(&mut TestGame) -> ObjectId) {
    let mut t = TestGame::new(2);
    let c = place(&mut t);
    let b = t.battlefield(P0, "Grizzly Bears");
    let pw = t.battlefield(P1, "Chandra Nalaar");
    let before = ntok(&t, P0);
    swing(&mut t, &[(c, obj(pw)), (b, pl(P1))]);
    assert_eq!(t.life(P1), 18, "the Bears' damage");
    assert!(t.counters(pw, "loyalty") < 6 || !t.on_battlefield(pw));
    assert_eq!(
        ntok(&t, P0),
        before,
        "another creature's damage; damage to a planeswalker"
    );
    t.g.deal_damage(c, pl(P1), 1, false);
    t.resolve_all();
    assert_eq!(t.life(P1), 17);
    assert_eq!(ntok(&t, P0), before, "noncombat damage");
}

/// `c` attacks P1 unblocked and deals it `n` damage.
fn hits(t: &mut TestGame, c: ObjectId, n: i32) {
    let life = t.life(P1);
    swing(t, &[(c, pl(P1))]);
    assert_eq!(t.life(P1), life - n);
}

#[test]
fn tokens_when_the_equipped_creature_deals_combat_damage() {
    cr!("111.1", "111.10a", "510.2", "603.2");
    cases(&[
        // "Equipped creature gets +1/+0 and has menace. Whenever equipped creature deals
        // combat damage to a player or battle, create a Treasure token."
        ("Beamtown Beatstick", |t, n| {
            cr!("310.6");
            near_misses(|t| {
                let e = t.battlefield(P0, n);
                let b = t.battlefield(P0, "Hill Giant");
                attach(t, e, b);
                b
            });
            let e = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Memnite");
            attach(t, e, b);
            assert!(kw(t, b, K::Menace));
            hits(t, b, 2);
            let ts = treasures(t, P0, 1);
            spend_treasure(t, ts[0]);
            my_turn(t);
            let battle = etb(t, P0, "Invasion of Zendikar");
            assert_eq!(t.counters(battle, "defense"), 3);
            swing(t, &[(b, obj(battle))]);
            assert_eq!(t.counters(battle, "defense"), 1);
            treasures(t, P0, 1);
        }),
        // "Equipped creature gets +2/+2 and has trample. Whenever equipped creature deals
        // combat damage to a player, choose a creature type. Create a Treasure token for each
        // creature you control of that type."
        ("Orcrist, Goblin-cleaver", |t, n| {
            near_misses(|t| {
                let e = t.battlefield(P0, n);
                let b = t.battlefield(P0, "Hill Giant");
                attach(t, e, b);
                b
            });
            let e = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P0, "Goblin Piker");
            t.battlefield(P1, "Grizzly Bears");
            attach(t, e, b);
            assert!(kw(t, b, K::Trample));
            let pick = |t: &mut TestGame, ty: &str| {
                let i = creature_type(ty);
                t.answer(P0, DecisionKind::Option, Answer::Index(i));
            };
            pick(t, "Bear");
            hits(t, b, 4);
            treasures(t, P0, 2);
            assert_eq!(
                last_options(t).len(),
                mtg_engine::types::subtype_lists().creature.len()
            );
            my_turn(t);
            pick(t, "Goblin");
            hits(t, b, 4);
            treasures(t, P0, 3);
            my_turn(t);
            pick(t, "Elf");
            hits(t, b, 4);
            treasures(t, P0, 3);
        }),
    ]);
}

#[test]
fn tokens_when_one_or_more_creatures_deal_combat_damage() {
    cr!("111.1", "510.2", "603.2", "603.2c");
    cases(&[
        // "The Nuka-Cola Challenge — Whenever one or more creatures you control deal combat
        // damage to a player, put a quest counter on Sierra and create a Food token. Whenever
        // you sacrifice a Food, target creature you control gets +X/+X until end of turn,
        // where X is the number of quest counters on Sierra."
        ("Sierra, Nuka's Biggest Fan", |t, n| {
            let s = t.battlefield(P0, n);
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            blocked_attack(t, a, theirs);
            ping(t, P0, pl(P1), 1);
            next_main(t, P1);
            let x = t.battlefield(P1, "Memnite");
            swing(t, &[(x, pl(P0))]);
            assert_eq!((t.life(P0), t.life(P1)), (19, 19));
            assert_eq!(
                (t.counters(s, "quest"), ntok(t, P0)),
                (0, 0),
                "damage to a creature; noncombat damage; an opponent's creature"
            );
            my_turn(t);
            let a = t.battlefield(P0, "Grizzly Bears");
            swing(t, &[(a, pl(P1)), (b, pl(P1))]);
            assert_eq!(t.counters(s, "quest"), 1);
            only(t, P0, 1, FOOD, &[]);
            my_turn(t);
            swing(t, &[(s, pl(P1))]);
            assert_eq!(t.counters(s, "quest"), 2);
            let f = only(t, P0, 2, FOOD, &[])[0];
            jump(t, P0);
            let foe = t.battlefield(P1, "Grizzly Bears");
            t.answer_targets(P0, &[obj(a)]);
            eat(t, f);
            assert!(exactly(&last_targets(t), &[obj(a), obj(b), obj(s)]));
            assert!(!last_targets(t).contains(&obj(foe)));
            assert_eq!((t.pt(a), t.pt(b)), ((4, 4), (2, 2)));
            next_turn(t);
            assert_eq!(t.pt(a), (2, 2), "until end of turn");
        }),
        // "Whenever one or more creatures you control that entered this turn deal combat
        // damage to a player, create a 5/5 red Dragon Spirit creature token with flying."
        ("Goro-Goro and Satoru", |t, n| {
            *t = TestGame::new(3);
            let c = t.battlefield(P0, n);
            let old = t.battlefield(P0, "Grizzly Bears");
            my_turn(t);
            swing(t, &[(old, pl(P1)), (c, pl(P1))]);
            assert_eq!(t.life(P1), 15);
            assert_eq!(ntok(t, P0), 0, "they entered in an earlier turn");
            next_main(t, P1);
            let x = t.battlefield(P1, "Grizzly Bears");
            swing(t, &[(x, pl(P0))]);
            assert_eq!(ntok(t, P0) + ntok(t, P1), 0, "an opponent's creature");
            my_turn(t);
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Grizzly Bears");
            ping(t, P0, pl(P1), 1);
            swing(t, &[(a, pl(P1)), (b, pl(P1)), (old, pl(P1))]);
            only(t, P0, 1, "5/5 red Dragon Spirit creature", &[K::Flying]);
            // Two players dealt damage: once for each.
            my_turn(t);
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Grizzly Bears");
            swing(t, &[(a, pl(P1)), (b, pl(P2))]);
            only(t, P0, 3, "5/5 red Dragon Spirit creature", &[K::Flying]);
        }),
        // "Whenever one or more nontoken creatures you control deal combat damage to a player,
        // create a 1/1 black Assassin creature token with menace."
        ("Rooftop Bypass", |t, n| {
            *t = TestGame::new(3);
            t.battlefield(P0, n);
            let assassin = "1/1 black Assassin creature";
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Pillarfield Ox");
            blocked_attack(t, a, theirs);
            t.g.deal_damage(b, pl(P1), 1, false);
            t.resolve_all();
            next_main(t, P1);
            swing(t, &[(theirs, pl(P0))]);
            assert_eq!(t.life(P0), 18);
            assert_eq!(
                ntok(t, P0) + ntok(t, P1),
                0,
                "damage to a creature; noncombat damage; an opponent's creature"
            );
            my_turn(t);
            let a = t.battlefield(P0, "Grizzly Bears");
            swing(t, &[(a, pl(P1)), (b, pl(P1))]);
            let x = only(t, P0, 1, assassin, &[K::Menace])[0];
            my_turn(t);
            let life = t.life(P1);
            swing(t, &[(x, pl(P1))]);
            assert_eq!(t.life(P1), life - 1);
            assert_eq!(ntok(t, P0), 1, "a token");
            my_turn(t);
            swing(t, &[(a, pl(P1)), (b, pl(P2))]);
            only(t, P0, 3, assassin, &[K::Menace]);
        }),
        // "Shrieking Gargoyles — Whenever this creature or another Tyranid you control deals
        // combat damage to a player, create a 1/1 blue Tyranid Gargoyle creature token with
        // flying."
        ("Tyranid Harridan", |t, n| {
            near_misses(|t| t.battlefield(P0, n));
            let c = t.battlefield(P0, n);
            let m = t.battlefield(P0, "Malanthrope");
            let gargoyle = "1/1 blue Tyranid Gargoyle creature";
            next_main(t, P1);
            let theirs = t.battlefield(P1, "Malanthrope");
            swing(t, &[(theirs, pl(P0))]);
            assert_eq!(t.life(P0), 18);
            assert_eq!(ntok(t, P0) + ntok(t, P1), 0, "an opponent's Tyranid");
            my_turn(t);
            hits(t, m, 2);
            let g = only(t, P0, 1, gargoyle, &[K::Flying])[0];
            my_turn(t);
            // Each of them triggers it: itself, and the Gargoyle (a Tyranid too).
            swing(t, &[(c, pl(P1)), (g, pl(P1))]);
            only(t, P0, 3, gargoyle, &[K::Flying]);
        }),
    ]);
}

#[test]
fn tokens_when_it_deals_combat_damage_to_a_player() {
    cr!("111.1", "510.2", "603.2", "700.2b");
    cases(&[
        // "Flying. Whenever Falcon and Redwing deal combat damage to a player, create that
        // many 1/1 white Bird creature tokens with flying, then put a +1/+1 counter on Falcon
        // and Redwing."
        ("Falcon and Redwing", |t, n| {
            near_misses(|t| t.battlefield(P0, n));
            let c = t.battlefield(P0, n);
            hits(t, c, 1);
            only(t, P0, 1, "1/1 white Bird creature", &[K::Flying]);
            assert_eq!((t.counters(c, "+1/+1"), t.pt(c)), (1, (2, 3)));
            my_turn(t);
            hits(t, c, 2);
            only(t, P0, 3, "1/1 white Bird creature", &[K::Flying]);
            assert_eq!(t.pt(c), (3, 4));
        }),
        // "Trample. Whenever this creature deals combat damage to a player, choose one — •
        // Put a +1/+1 counter on target Wolf you control. • Create a Treasure token."
        ("Bejeweled Warg", |t, n| {
            near_misses(|t| t.battlefield(P0, n));
            let c = t.battlefield(P0, n);
            let w = t.battlefield(P0, "Watchwolf");
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Watchwolf");
            mode(t, 1);
            hits(t, c, 3);
            assert_eq!(mode_choices(t), vec![vec![0, 1]]);
            let ts = treasures(t, P0, 1);
            assert_eq!(t.counters(c, "+1/+1") + t.counters(w, "+1/+1"), 0);
            spend_treasure(t, ts[0]);
            my_turn(t);
            mode(t, 0);
            t.answer_targets(P0, &[obj(w)]);
            hits(t, c, 3);
            assert!(exactly(&last_targets(t), &[obj(c), obj(w)]));
            assert_eq!((t.counters(c, "+1/+1"), t.counters(w, "+1/+1")), (0, 1));
            assert_eq!(ntok(t, P0), 0, "one mode");
        }),
        // "Whenever this creature deals combat damage to a player, create a 1/1 blue Illusion
        // creature token with flying."
        ("Moonblade Shinobi", |t, n| {
            cr!("702.49a", "702.49c");
            near_misses(|t| t.battlefield(P0, n));
            // Put onto the battlefield attacking with ninjutsu {2}{U}.
            let b = t.battlefield(P0, "Grizzly Bears");
            t.lands(P0, "Island", 3);
            let c = t.hand(P0, n);
            declare(t, &[(b, pl(P1))]);
            go_to(t, Step::DeclareBlockers);
            t.answer_choose(P0, &[obj(b)]);
            act(t, P0, c, "ninjutsu", &[]).expect("ninjutsu");
            t.resolve_all();
            assert!(t.in_hand(P0, "Grizzly Bears"));
            assert!(tapped(t, c) && t.g.is_attacking(t.g.current(c)));
            go_to(t, Step::CombatDamage);
            t.resolve_all();
            assert_eq!(t.life(P1), 17);
            only(t, P0, 1, "1/1 blue Illusion creature", &[K::Flying]);
        }),
        // "Whenever this creature deals combat damage to a player, create a 1/1 colorless Sand
        // creature token for each land you control."
        ("Dune-Brood Nephilim", |t, n| {
            t.lands(P0, "Forest", 2);
            t.battlefield(P0, "Tranquil Thicket");
            t.battlefield(P0, "Sol Ring");
            t.lands(P1, "Forest", 2);
            near_misses(|t| {
                t.battlefield(P0, "Forest");
                t.battlefield(P0, n)
            });
            let c = t.battlefield(P0, n);
            hits(t, c, 3);
            only(t, P0, 3, "1/1 colorless Sand creature", &[]);
        }),
        // "Whenever this creature deals combat damage to a player, create a 2/1 black Spider
        // creature token with reach and menace."
        ("Drider", |t, n| {
            near_misses(|t| t.battlefield(P0, n));
            let c = t.battlefield(P0, n);
            hits(t, c, 4);
            only(
                t,
                P0,
                1,
                "2/1 black Spider creature",
                &[K::Reach, K::Menace],
            );
        }),
        // "Whenever this creature deals combat damage to a player, create a 3/2 colorless
        // Eldrazi Horror creature token." (The back face: "{5}{G}: Transform this creature.")
        ("Shrill Howler // Howling Chorus", |t, n| {
            near_misses(|t| back_face(t, P0, n));
            let c = t.battlefield(P0, n);
            hits(t, c, 3);
            assert_eq!(ntok(t, P0), 0, "the front face");
            my_turn(t);
            t.lands(P0, "Forest", 6);
            act(t, P0, c, "transform", &[]).unwrap();
            t.resolve_all();
            assert_eq!(t.pt(c), (3, 5));
            hits(t, c, 3);
            only(t, P0, 1, "3/2 colorless Eldrazi Horror creature", &[]);
        }),
        // "Menace. Whenever Lathril deals combat damage to a player, create that many 1/1
        // green Elf Warrior creature tokens."
        ("Lathril, Blade of the Elves", |t, n| {
            near_misses(|t| t.battlefield(P0, n));
            let c = t.battlefield(P0, n);
            hits(t, c, 2);
            only(t, P0, 2, "1/1 green Elf Warrior creature", &[]);
            my_turn(t);
            p0_casts(t, "Giant Growth", &[obj(c)]);
            hits(t, c, 5);
            only(t, P0, 7, "1/1 green Elf Warrior creature", &[]);
        }),
        // "Trample, prowess. Whenever Elsha deals combat damage to a player, create that many
        // 1/1 white Monk creature tokens with prowess."
        ("Elsha, Threefold Master", |t, n| {
            near_misses(|t| t.battlefield(P0, n));
            let c = with_p1p1(t, P0, n, 2);
            // Trample: a 1/1 blocker takes 1 of the 3 damage.
            let b = t.battlefield(P1, "Memnite");
            t.answer(P0, DecisionKind::Damage, Answer::Numbers(vec![1, 2]));
            t.attack(&[(c, pl(P1))], &[(b, c)]);
            t.resolve_all();
            assert_eq!(t.life(P1), 18);
            let ms = only(t, P0, 2, "1/1 white Monk creature", &[K::Prowess]);
            p0_casts(t, "Opt", &[]);
            assert_eq!(t.pt(ms[0]), (2, 2), "prowess");
        }),
        // "Whenever Ant-Man deals combat damage to a player, create that many Treasure
        // tokens."
        ("Ant-Man, Elusive Avenger", |t, n| {
            near_misses(|t| t.battlefield(P0, n));
            let c = with_p1p1(t, P0, n, 2);
            hits(t, c, 3);
            let ts = treasures(t, P0, 3);
            spend_treasure(t, ts[0]);
        }),
        // "Whenever Cadira deals combat damage to a player, for each token you control, create
        // a 1/1 white Rabbit creature token."
        ("Cadira, Caller of the Small", |t, n| {
            near_misses(|t| {
                p0_casts(t, "Raise the Alarm", &[]);
                t.battlefield(P0, n)
            });
            let c = t.battlefield(P0, n);
            hits(t, c, 3);
            assert_eq!(ntok(t, P0), 0, "no tokens");
            my_turn(t);
            p0_casts(t, "Raise the Alarm", &[]);
            p0_casts(t, "Strike It Rich", &[]);
            p1_casts(t, "Strike It Rich", &[]);
            hits(t, c, 3);
            let rs = tokens(t, P0, "Rabbit");
            assert_eq!((rs.len(), ntok(t, P0)), (3, 6));
            for r in rs {
                check_token(t, r, "1/1 white Rabbit creature", &[]);
            }
        }),
        // "Flying. Whenever this creature deals combat damage to a player, roll a d20. You
        // create a number of 1/1 blue Faerie Dragon creature tokens with flying equal to the
        // result."
        ("Ancient Gold Dragon", |t, n| {
            cr!("706.2", "706.4");
            near_misses(|t| t.battlefield(P0, n));
            let c = t.battlefield(P0, n);
            t.g.dice.loaded.push_back(4);
            hits(t, c, 7);
            only(t, P0, 4, "1/1 blue Faerie Dragon creature", &[K::Flying]);
        }),
        // "Flying. Whenever this creature deals combat damage to a player, roll a d20. You
        // create a number of Treasure tokens equal to the result."
        ("Ancient Copper Dragon", |t, n| {
            cr!("706.2", "706.4");
            near_misses(|t| t.battlefield(P0, n));
            let c = t.battlefield(P0, n);
            t.g.dice.loaded.push_back(13);
            hits(t, c, 6);
            let ts = treasures(t, P0, 13);
            spend_treasure(t, ts[0]);
        }),
    ]);
}

/// `n` enters, then another creature enters and attacks: `made` tokens as it entered, and
/// no more. It's then P0's next turn. Returns it.
fn enters(t: &mut TestGame, n: &str, made: usize) -> ObjectId {
    let c = etb(t, P0, n);
    assert_eq!(ntok(t, P0), made, "as it enters");
    let b = etb(t, P0, "Hexplate Golem");
    t.g.objects[b.0 as usize].summoning_sick = false;
    let life = t.life(P1);
    swing(t, &[(b, pl(P1))]);
    assert_eq!(t.life(P1), life - 5);
    assert_eq!(ntok(t, P0), made, "another creature entered and attacked");
    t.g.exile_object(b, None);
    my_turn(t);
    c
}

#[test]
fn tokens_when_it_enters_or_attacks() {
    cr!("111.1", "508.3a", "603.2", "603.6a");
    cases(&[
        // "Whenever Aang and Katara enter or attack, create X 1/1 white Ally creature tokens,
        // where X is the number of tapped artifacts and/or creatures you control."
        ("Aang and Katara", |t, n| {
            let ally = "1/1 white Ally creature";
            for x in ["Sol Ring", "Grizzly Bears", "Memnite", "Forest"] {
                let c = t.battlefield(P0, x);
                t.g.tap(c);
                t.battlefield(P0, x);
                let c = t.battlefield(P1, x);
                t.g.tap(c);
            }
            // A tapped artifact, a creature and an artifact creature.
            let c = etb(t, P0, n);
            only(t, P0, 3, ally, &[]);
            my_turn(t);
            assert_eq!(ntok(t, P0), 3);
            let r = t.battlefield(P0, "Sol Ring");
            t.g.tap(r);
            // It's tapped itself, attacking.
            swing(t, &[(c, pl(P1))]);
            only(t, P0, 5, ally, &[]);
            my_turn(t);
            let b = t.named_on_battlefield("Grizzly Bears")[0];
            swing(t, &[(b, pl(P1))]);
            assert_eq!(ntok(t, P0), 5, "another creature attacked");
        }),
        // "Whenever Galadriel enters or attacks, choose one — • Put a +1/+1 counter on another
        // target creature. • Create a Food token. • Create a Treasure token."
        ("Galadriel, Gift-Giver", |t, n| {
            cr!("115.1", "700.2b");
            mode(t, 1);
            let c = enters(t, n, 1);
            assert_eq!(mode_choices(t), vec![vec![1, 2]], "no other creature");
            let f = only(t, P0, 1, FOOD, &[])[0];
            eat(t, f);
            mode(t, 2);
            swing(t, &[(c, pl(P1))]);
            let ts = treasures(t, P0, 1);
            spend_treasure(t, ts[0]);
            my_turn(t);
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            t.battlefield(P1, "Sol Ring");
            mode(t, 0);
            t.answer_targets(P0, &[obj(b)]);
            swing(t, &[(c, pl(P1))]);
            assert_eq!(mode_choices(t).pop(), Some(vec![0, 1, 2]));
            assert!(exactly(&last_targets(t), &[obj(b), obj(theirs)]));
            assert_eq!((t.counters(b, "+1/+1"), ntok(t, P0)), (1, 0));
        }),
        // "Vigilance. Whenever this creature enters or attacks, create a Map token."
        ("Sentinel of the Nameless City", |t, n| {
            let c = enters(t, n, 1);
            let m = only(t, P0, 1, MAP, &[])[0];
            ruling!("Sentinel of the Nameless City", "Otherwise, they'll put a +1/+1 counter on that creature, then choose to either leave that card on top of their library or put it into their graveyard.");
            use_map(t, m, c);
            swing(t, &[(c, pl(P1))]);
            only(t, P0, 1, MAP, &[]);
        }),
        // "Whenever Michelangelo enters or attacks, create a Mutagen token."
        ("Michelangelo, Mutant BFF", |t, n| {
            let c = enters(t, n, 1);
            let m = only(t, P0, 1, MUTAGEN, &[])[0];
            ruling!(
                "Michelangelo, Mutant BFF",
                "Each one is a colorless artifact with the artifact subtype Mutagen"
            );
            use_mutagen(t, m, c);
            assert_eq!(t.pt(c), (5, 5));
            swing(t, &[(c, pl(P1))]);
            only(t, P0, 1, MUTAGEN, &[]);
        }),
        // "Whenever this creature enters or attacks, create a green and white Elemental
        // creature token with 'This token's power and toughness are each equal to the number
        // of creatures you control.'"
        ("Vernal Sovereign", |t, n| {
            let c = enters(t, n, 1);
            t.battlefield(P1, "Grizzly Bears");
            only(t, P0, 1, "2/2 green and white Elemental creature", &[]);
            swing(t, &[(c, pl(P1))]);
            only(t, P0, 2, "3/3 green and white Elemental creature", &[]);
            t.battlefield(P0, "Grizzly Bears");
            only(t, P0, 2, "4/4 green and white Elemental creature", &[]);
        }),
        // "This Vehicle enters with X +1/+1 counters on it. Whenever this Vehicle enters or
        // attacks, create a number of 1/1 white Soldier creature tokens equal to the number of
        // +1/+1 counters on it. Crew 2"
        ("Royal Talon Fighter Jet", |t, n| {
            t.lands(P0, "Plains", 5);
            let h = t.hand(P0, n);
            let c = t.cast(P0, h).x(3).go();
            t.resolve_all();
            let c = t.g.current(c);
            assert_eq!(t.counters(c, "+1/+1"), 3);
            only(t, P0, 3, "1/1 white Soldier creature", &[]);
            let b = t.battlefield(P0, "Grizzly Bears");
            swing(t, &[(b, pl(P1))]);
            assert_eq!(ntok(t, P0), 3, "another creature attacked");
            my_turn(t);
            t.g.add_counters(obj(c), "charge", 1, None);
            t.g.remove_counters(obj(c), "+1/+1", 1);
            crew(t, c, &[b]);
            swing(t, &[(c, pl(P1))]);
            only(t, P0, 5, "1/1 white Soldier creature", &[]);
        }),
        // "Whenever this creature enters or attacks, create two 1/1 black Rat creature tokens
        // with 'This token can't block.' Then if you control five or more Rats, each Rat you
        // control gets +2/+0 until end of turn."
        ("Ogre Chitterlord", |t, n| {
            let rat = t.battlefield(P0, "Muck Rats");
            let other = t.battlefield(P0, "Muck Rats");
            let theirs = t.battlefield(P1, "Muck Rats");
            let c = enters(t, n, 2);
            let rs = only(t, P0, 2, "1/1 black Rat creature", &[]);
            assert!(rs.iter().all(|r| !t.g.can_block_at_all(*r)), "can't block");
            assert!(t.g.can_block_at_all(rat));
            kill(t, other);
            swing(t, &[(c, pl(P1))]);
            only(t, P0, 4, "3/1 black Rat creature", &[]);
            assert_eq!((t.pt(rat), t.pt(theirs), t.pt(c)), ((3, 1), (1, 1), (6, 5)));
            next_turn(t);
            only(t, P0, 4, "1/1 black Rat creature", &[]);
            // Four Rats as it enters: no bonus.
            let mut t2 = TestGame::new(2);
            t2.lands(P0, "Muck Rats", 2);
            etb(&mut t2, P0, n);
            only(&t2, P0, 2, "1/1 black Rat creature", &[]);
        }),
        // "Impending 4—{2}{W}{W}. Whenever this permanent enters or attacks, create two 2/1
        // white Insect creature tokens with flying."
        ("Overlord of the Mistmoors", |t, n| {
            cr!("702.176a");
            let insect = "2/1 white Insect creature";
            let c = enters(t, n, 2);
            only(t, P0, 2, insect, &[K::Flying]);
            swing(t, &[(c, pl(P1))]);
            only(t, P0, 4, insect, &[K::Flying]);
            // Cast for its impending cost: a permanent that isn't a creature.
            let mut t2 = TestGame::new(2);
            t2.lands(P0, "Plains", 4);
            let h = t2.hand(P0, n);
            t2.cast(P0, h)
                .method(CastMethod::Keyword(K::Impending))
                .go();
            t2.resolve_all();
            let c = t2.g.current(h);
            assert!(!t2.obj_now(c).is_creature());
            assert_eq!(t2.counters(c, "time"), 4);
            only(&t2, P0, 2, insect, &[K::Flying]);
        }),
        // "Whenever this creature enters or attacks, you lose 1 life and create a Junk token.
        // Whenever a token you control leaves the battlefield, put a +1/+1 counter on this
        // creature."
        ("Boomer Scrapper", |t, n| {
            let c = enters(t, n, 1);
            assert_eq!(t.life(P0), 19);
            let j = only(t, P0, 1, JUNK, &[])[0];
            use_junk(t, j);
            assert_eq!(t.counters(c, "+1/+1"), 1, "a token left the battlefield");
            swing(t, &[(c, pl(P1))]);
            assert_eq!(t.life(P0), 18);
            only(t, P0, 1, JUNK, &[]);
        }),
    ]);
}
