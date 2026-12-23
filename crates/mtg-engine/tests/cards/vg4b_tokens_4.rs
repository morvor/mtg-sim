//! Structure-coverage tests (item `verified-gap-4`): triggered abilities that create
//! tokens when creatures attack (or block), each alone keeping a round-trip card from
//! being verified. Each case provokes its trigger, checks exactly what is created (count,
//! types, colors, power and toughness, keywords, tapped and attacking, abilities), and
//! provokes a near miss for every qualifier of the trigger.

use super::vg4b_common::*;

/// In a copy of the game, P1 gains control of `token` before P0's end step: P0 can't sacrifice
/// it then.
fn kept_by_p1(t: &TestGame, token: ObjectId) {
    cr!("701.21a");
    let mut f = fork(t);
    let magic = f.battlefield(P1, "Control Magic");
    attach(&mut f, magic, token);
    assert_eq!(f.obj_now(token).controller, P1);
    p0_end(&mut f);
    assert!(f.on_battlefield(token), "P0 doesn't control it");
}

/// Another creature P0 controls attacks alone; `n`'s attack trigger makes nothing. Then
/// it's P0's next turn.
fn other_attacks(t: &mut TestGame) {
    let b = t.battlefield(P0, "Grizzly Bears");
    let before = ntok(t, P0);
    let life = t.life(P1);
    swing(t, &[(b, pl(P1))]);
    assert!(t.life(P1) < life, "the Bears attacked");
    assert_eq!(ntok(t, P0), before, "another creature attacked");
    my_turn(t);
}

#[test]
fn tokens_when_you_attack() {
    cr!("111.1", "508.3c", "508.3d", "508.4", "603.2", "603.2c", "603.7");
    cases(&[
        // "Hideaway 5. Whenever you attack with one or more creatures, create that many 1/1
        // green and white Citizen creature tokens. Then if you control ten or more creatures,
        // you may play the exiled card without paying its mana cost."
        ("Rabble Rousing", |t, n| {
            cr!("702.75a");
            let golem = t.exile(P0, "Hexplate Golem");
            let w = t.library_top(P0, "Craw Wurm");
            t.answer_choose(P0, &[obj(w)]);
            etb(t, P0, n);
            assert_eq!(t.zone(w), Zone::Exile);
            jump(t, P1);
            let theirs = t.battlefield(P1, "Memnite");
            swing(t, &[(theirs, pl(P0))]);
            assert_eq!(ntok(t, P0) + ntok(t, P1), 0, "an opponent attacked");
            my_turn(t);
            let cs = t.lands(P0, "Grizzly Bears", 7);
            swing(t, &[(cs[0], pl(P1)), (cs[1], pl(P1))]);
            only(t, P0, 2, "1/1 green and white Citizen creature", &[]);
            assert_eq!(yn(t), 0, "nine creatures");
            my_turn(t);
            t.answer_yes(P0, false);
            swing(t, &[(cs[0], pl(P1))]);
            only(t, P0, 3, "1/1 green and white Citizen creature", &[]);
            assert_eq!((yn(t), t.zone(w)), (1, Zone::Exile), "ten; declined");
            my_turn(t);
            t.answer_yes(P0, true);
            swing(t, &[(cs[0], pl(P1))]);
            assert_eq!(ntok(t, P0), 4);
            assert_eq!(count_named(t, P0, "Craw Wurm"), 1, "cast for free");
            assert_eq!(t.zone(golem), Zone::Exile, "exiled by something else");
            only_asked(t, P0);
        }),
        // "Creatures you control get +1/+0. Whenever you attack, create a 1/1 red Warrior
        // creature token that's tapped and attacking. Sacrifice it at the beginning of the
        // next end step."
        ("War Effort", |t, n| {
            t.battlefield(P0, n);
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Grizzly Bears");
            declare(t, &[(a, pl(P1)), (b, pl(P1))]);
            go_to(t, Step::DeclareAttackers);
            t.resolve_all();
            // One 1/1 for both attackers, with +1/+0 as a creature you control.
            let w = only(t, P0, 1, "tapped attacking 2/1 red Warrior creature", &[])[0];
            assert!(t.g.is_attacking(w));
            go_to(t, Step::PostcombatMain);
            assert_eq!(t.life(P1), 12, "3 + 3 + 2");
            assert!(t.on_battlefield(w));
            kept_by_p1(t, w);
            p0_end(t);
            assert_eq!(ntok(t, P0), 0);
            assert_eq!(went_to(t, w), Some(Zone::Graveyard(P0)), "sacrificed");
            next_main(t, P1);
            let theirs = t.battlefield(P1, "Memnite");
            swing(t, &[(theirs, pl(P0))]);
            assert_eq!(t.life(P0), 19);
            assert_eq!(ntok(t, P0) + ntok(t, P1), 0, "an opponent attacked");
        }),
        // "Whenever you attack, you create a Food token for each player being attacked."
        ("Apothecary White", |t, n| {
            *t = TestGame::new(3);
            t.battlefield(P0, n);
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Grizzly Bears");
            swing(t, &[(a, pl(P1)), (b, pl(P1))]);
            let f = only(t, P0, 1, FOOD, &[])[0];
            jump(t, P0);
            eat(t, f);
            my_turn(t);
            swing(t, &[(a, pl(P1)), (b, pl(P2))]);
            only(t, P0, 2, FOOD, &[]);
            my_turn(t);
            let pw = t.battlefield(P1, "Chandra Nalaar");
            swing(t, &[(a, obj(pw))]);
            assert_eq!(t.counters(pw, "loyalty"), 4);
            assert_eq!(ntok(t, P0), 2, "a planeswalker, not a player");
            next_main(t, P1);
            let theirs = t.battlefield(P1, "Memnite");
            swing(t, &[(theirs, pl(P0))]);
            assert_eq!(ntok(t, P0), 2, "an opponent attacked");
        }),
    ]);
}

#[test]
fn tokens_when_one_or_more_creatures_attack() {
    cr!("111.1", "508.1m", "508.3a", "603.2", "603.2c", "702.122a");
    cases(&[
        // "Whenever one or more Dinosaurs you control attack, create that many Treasure
        // tokens."
        ("Poetic Ingenuity", |t, n| {
            t.battlefield(P0, n);
            t.battlefield(P0, "Grazing Whiptail");
            let a = t.battlefield(P0, "Frenzied Raptor");
            let b = t.battlefield(P0, "Grazing Whiptail");
            let d = t.battlefield(P0, "Frenzied Raptor");
            let c = t.battlefield(P0, "Grizzly Bears");
            swing(t, &[(c, pl(P1))]);
            assert_eq!(ntok(t, P0), 0, "not a Dinosaur");
            next_main(t, P1);
            let theirs = t.battlefield(P1, "Frenzied Raptor");
            swing(t, &[(theirs, pl(P0))]);
            assert_eq!(t.life(P0), 16);
            assert_eq!(ntok(t, P0) + ntok(t, P1), 0, "an opponent's Dinosaur");
            my_turn(t);
            swing(t, &[a, b, d, c].map(|x| (x, pl(P1))));
            let ts = treasures(t, P0, 3);
            spend_treasure(t, ts[0]);
        }),
        // "Whenever one or more Vehicles you control attack, create a 1/1 colorless Pilot
        // creature token with 'This token crews Vehicles as though its power were 2
        // greater.' Crew 2"
        ("Prodigy's Prototype", |t, n| {
            let v = t.battlefield(P0, n);
            let v2 = t.battlefield(P0, "Sky Skiff");
            other_attacks(t);
            next_main(t, P1);
            let theirs = t.battlefield(P1, "Sky Skiff");
            let crew_ = t.battlefield(P1, "Memnite");
            tap_for(t, P1, theirs, "Crew", &[crew_]).unwrap();
            swing(t, &[(theirs, pl(P0))]);
            assert_eq!(t.life(P0), 18);
            assert_eq!(ntok(t, P0) + ntok(t, P1), 0, "an opponent's Vehicle");
            my_turn(t);
            let b = t.battlefield(P0, "Grizzly Bears");
            let m = t.battlefield(P0, "Memnite");
            crew(t, v, &[b]);
            crew(t, v2, &[m]);
            swing(t, &[(v, pl(P1)), (v2, pl(P1))]);
            let p = only(t, P0, 1, "1/1 colorless Pilot creature +1", &[])[0];
            // As though its power were 3: crew 3, not crew 4.
            let four = t.battlefield(P0, "Aradara Express");
            assert!(!alone_can(t, four, "Crew", p), "crew 4");
            let three = t.battlefield(P0, "Raiders' Karve");
            let m = t.battlefield(P0, "Memnite");
            assert!(!alone_can(t, three, "Crew", m), "a 1/1 Memnite");
            assert!(alone_can(t, three, "Crew", p));
            assert!(tapped(t, p));
            // Another Vehicle attacks alone.
            my_turn(t);
            crew(t, v2, &[m]);
            swing(t, &[(v2, pl(P1))]);
            assert_eq!(ntok(t, P0), 2);
        }),
        // "Whenever one or more nontoken Villains you control attack a player, you create a
        // 2/1 black Villain creature token with menace."
        ("Crimson Cowl, Master of Evil", |t, n| {
            *t = TestGame::new(3);
            let c = t.battlefield(P0, n);
            let g = t.battlefield(P0, "Ghost, Spectral Saboteur");
            let villain = "2/1 black Villain creature";
            other_attacks(t);
            let pw = t.battlefield(P1, "Chandra Nalaar");
            swing(t, &[(c, obj(pw))]);
            assert_eq!(t.counters(pw, "loyalty"), 5);
            assert_eq!(ntok(t, P0), 0, "attacking a planeswalker");
            next_main(t, P1);
            let theirs = t.battlefield(P1, "Ghost, Spectral Saboteur");
            swing(t, &[(theirs, pl(P0))]);
            assert_eq!(ntok(t, P0) + ntok(t, P1), 0, "an opponent's Villain");
            my_turn(t);
            swing(t, &[(c, pl(P1)), (g, pl(P1))]);
            let v = only(t, P0, 1, villain, &[K::Menace])[0];
            my_turn(t);
            swing(t, &[(v, pl(P1))]);
            assert_eq!(ntok(t, P0), 1, "a token");
            my_turn(t);
            // Once for each player attacked, as the rulings on the same words say (Demonic
            // Covenant, Dollmaker's Shop: "will trigger once for each player you attack").
            swing(t, &[(c, pl(P1)), (g, pl(P2))]);
            only(t, P0, 3, villain, &[K::Menace]);
        }),
    ]);
}

#[test]
fn tokens_when_the_equipped_creature_attacks() {
    cr!("111.1", "111.10d", "508.3a", "603.2", "701.21a", "702.164c");
    cases(&[
        // "Equipped creature gets +2/+0. Whenever equipped creature attacks, create a 1/1
        // colorless Phyrexian Mite artifact creature token with toxic 1 and 'This token
        // can't block.'"
        ("Infested Fleshcutter", |t, n| {
            let e = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            attach(t, e, b);
            assert_eq!(t.pt(b), (4, 2));
            other_attacks(t);
            let life = t.life(P1);
            swing(t, &[(b, pl(P1))]);
            assert_eq!((t.life(P1), poison(t, P1)), (life - 4, 0));
            let m = only(
                t,
                P0,
                1,
                "1/1 colorless Phyrexian Mite artifact creature +1",
                &[K::Toxic],
            )[0];
            assert!(!t.g.can_block_at_all(m), "this token can't block");
            assert!(t
                .g
                .can_block_at_all(t.named_on_battlefield("Grizzly Bears")[1]));
            my_turn(t);
            ruling!(
                "Infested Fleshcutter",
                "Toxic doesn't change the amount of combat damage a creature deals."
            );
            swing(t, &[(m, pl(P1))]);
            assert_eq!((t.life(P1), poison(t, P1)), (life - 5, 1), "toxic 1");
        }),
        // "Equipped creature gets +2/+0 and has menace. Whenever equipped creature attacks,
        // defending player sacrifices a creature of their choice. If they do, you create a
        // Walker token."
        ("Gisa's Favorite Shovel", |t, n| {
            *t = TestGame::new(3);
            let e = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            attach(t, e, b);
            assert!(kw(t, b, K::Menace) && t.pt(b) == (4, 2));
            let x = t.battlefield(P1, "Craw Wurm");
            let y = t.battlefield(P1, "Memnite");
            t.battlefield(P1, "Sol Ring");
            let z = t.battlefield(P2, "Memnite");
            other_attacks(t);
            assert!(t.on_battlefield(x) && t.on_battlefield(y));
            t.answer_choose(P1, &[obj(x)]);
            swing(t, &[(b, pl(P1))]);
            assert!(exactly(&last_offered(t), &[obj(x), obj(y)]));
            assert!(!t.on_battlefield(x) && t.on_battlefield(y) && t.on_battlefield(z));
            only(t, P0, 1, "2/2 black Zombie creature named Walker", &[]);
            my_turn(t);
            swing(t, &[(b, pl(P1))]);
            assert!(!t.on_battlefield(y));
            assert_eq!(ntok(t, P0), 2);
            my_turn(t);
            swing(t, &[(b, pl(P1))]);
            assert_eq!(ntok(t, P0), 2, "no creature to sacrifice");
        }),
    ]);
}

#[test]
fn tokens_when_it_attacks_or_blocks() {
    cr!("111.1", "508.3a", "509.1i", "603.2");
    cases(&[
        // "Vigilance. Whenever this creature attacks or blocks, create a 1/1 colorless
        // Spirit creature token." (The back face.)
        (
            "The Restoration of Eiganjo // Architect of Restoration",
            |t, n| {
                let c = back_face(t, P0, n);
                assert_eq!(t.pt(c), (3, 4));
                attacks_or_blocks(t, c, "1/1 colorless Spirit creature");
            },
        ),
        // "Whenever this creature attacks or blocks, create a Food token."
        ("Savvy Hunter", |t, n| {
            let c = t.battlefield(P0, n);
            attacks_or_blocks(t, c, FOOD);
            my_turn(t);
            let f = all_tokens(t, P0)[0];
            eat(t, f);
        }),
    ]);
}

/// "Whenever this creature attacks or blocks, create a [desc] token": another creature
/// attacks or blocks; then it attacks, and then it blocks.
fn attacks_or_blocks(t: &mut TestGame, c: ObjectId, desc: &str) {
    other_attacks(t);
    swing(t, &[(c, pl(P1))]);
    only(t, P0, 1, desc, &[]);
    let w = t.battlefield(P0, "Pillarfield Ox");
    block_p1(t, w);
    assert_eq!(ntok(t, P0), 1, "another creature blocked");
    block_p1(t, c);
    only(t, P0, 2, desc, &[]);
}

/// "Whenever this creature attacks while saddled, create a [desc] token. Saddle N": it
/// attacks without being saddled, another creature attacks while it's saddled, it attacks
/// saddled, and then a turn later, no longer saddled.
fn while_saddled(t: &mut TestGame, n: &str, by: &str, too_weak: &str, desc: &str, kws: &[K]) {
    let c = t.battlefield(P0, n);
    let rider = t.battlefield(P0, by);
    let weak = t.battlefield(P0, too_weak);
    let life = t.life(P1);
    swing(t, &[(c, pl(P1))]);
    assert!(t.life(P1) < life);
    assert_eq!(ntok(t, P0), 0, "it wasn't saddled");
    my_turn(t);
    assert!(!alone_can(t, c, "Saddle", weak), "too little power");
    saddle(t, c, &[rider]);
    other_attacks(t);
    saddle(t, c, &[rider]);
    assert!(tapped(t, rider));
    swing(t, &[(c, pl(P1))]);
    only(t, P0, 1, desc, kws);
    my_turn(t);
    swing(t, &[(c, pl(P1))]);
    assert_eq!(ntok(t, P0), 1, "saddled in an earlier turn");
}

#[test]
fn tokens_when_it_attacks_while_saddled() {
    cr!("111.1", "508.3a", "603.2", "702.171a", "702.171b");
    cases(&[
        // "Vigilance. Whenever this creature attacks while saddled, create a 1/1 white Sheep
        // creature token. Saddle 2"
        ("Bridled Bighorn", |t, n| {
            ruling!(
                "Bridled Bighorn",
                "Creatures with saddle can attack or block as normal even if they aren’t saddled."
            );
            while_saddled(
                t,
                n,
                "Grizzly Bears",
                "Memnite",
                "1/1 white Sheep creature",
                &[],
            );
        }),
        // "First strike, lifelink. Whenever this creature attacks while saddled, create a 3/3
        // white Angel creature token with flying. Saddle 4"
        ("Seraphic Steed", |t, n| {
            while_saddled(
                t,
                n,
                "Craw Wurm",
                "Hill Giant",
                "3/3 white Angel creature",
                &[K::Flying],
            );
        }),
        // "Whenever this creature attacks while saddled, create a Treasure token. Saddle 1"
        ("Gilded Ghoda", |t, n| {
            ruling!(
                "Gilded Ghoda",
                "It won’t stop being saddled until the turn ends or it leaves the battlefield."
            );
            while_saddled(t, n, "Memnite", "Phyrexian Walker", TREASURE, &[]);
            let ts = all_tokens(t, P0);
            spend_treasure(t, ts[0]);
        }),
    ]);
}

#[test]
fn tokens_when_it_attacks() {
    cr!("111.1", "111.4", "508.3a", "603.2", "603.4");
    cases(&[
        // "Whenever Cult of Skaro attacks, choose one at random — • Thay — Put a +1/+1
        // counter on each artifact creature you control. • Caan — Draw two cards. • Sec —
        // Create a 3/3 black Dalek artifact creature token with menace. • Jast — Each
        // opponent loses 4 life."
        ("Cult of Skaro", |_, n| {
            cr!("700.2b");
            let mut seen = [false; 4];
            for seed in 0..40 {
                let mut t = TestGame::with_config(
                    3,
                    GameConfig {
                        seed,
                        ..Default::default()
                    },
                );
                let c = t.battlefield(P0, n);
                let mem = t.battlefield(P0, "Memnite");
                let bear = t.battlefield(P0, "Grizzly Bears");
                let theirs = t.battlefield(P1, "Memnite");
                let ring = t.battlefield(P0, "Sol Ring");
                if seed == 0 {
                    other_attacks(&mut t);
                    assert_eq!((t.life(P2), t.hand_size(P0)), (20, 1), "no mode happened");
                    continue;
                }
                declare(&mut t, &[(c, pl(P1))]);
                go_to(&mut t, Step::DeclareAttackers);
                t.resolve_all();
                assert!(mode_choices(&t).is_empty(), "nobody chooses");
                let thay = [c, mem].map(|x| t.counters(x, "+1/+1"));
                let others = [bear, theirs, ring].map(|x| t.counters(x, "+1/+1"));
                assert_eq!(others, [0, 0, 0], "artifact creatures you control");
                assert_eq!((t.hand_size(P1), t.hand_size(P2)), (0, 0));
                let lives = (t.life(P0), t.life(P1), t.life(P2));
                let got = (thay, t.hand_size(P0), ntok(&t, P0), lives);
                let i = [
                    ([1, 1], 0, 0, (20, 20, 20)),
                    ([0, 0], 2, 0, (20, 20, 20)),
                    ([0, 0], 0, 1, (20, 20, 20)),
                    ([0, 0], 0, 0, (20, 16, 16)),
                ]
                .iter()
                .position(|m| *m == got)
                .unwrap_or_else(|| panic!("not one mode: {got:?}"));
                if i == 2 {
                    only(&t, P0, 1, "3/3 black Dalek artifact creature", &[K::Menace]);
                }
                seen[i] = true;
            }
            assert_eq!(seen, [true; 4], "every mode can be chosen");
        }),
        // "Whenever Myrel attacks, create X 1/1 colorless Soldier artifact creature tokens,
        // where X is the number of Soldiers you control."
        ("Myrel, Shield of Argive", |t, n| {
            let c = t.battlefield(P0, n);
            t.battlefield(P0, "Elite Vanguard");
            t.battlefield(P1, "Elite Vanguard");
            other_attacks(t);
            swing(t, &[(c, pl(P1))]);
            only(t, P0, 2, "1/1 colorless Soldier artifact creature", &[]);
            my_turn(t);
            swing(t, &[(c, pl(P1))]);
            only(t, P0, 6, "1/1 colorless Soldier artifact creature", &[]);
        }),
        // "Whenever Queen Brahne attacks, create a 0/1 black Wizard creature token with
        // 'Whenever you cast a noncreature spell, this token deals 1 damage to each
        // opponent.'"
        ("Queen Brahne", |t, n| {
            *t = TestGame::new(3);
            let c = t.battlefield(P0, n);
            other_attacks(t);
            swing(t, &[(c, pl(P1))]);
            let w = only(t, P0, 1, "0/1 black Wizard creature +1", &[])[0];
            jump(t, P0);
            let lives = (t.life(P0), t.life(P1), t.life(P2));
            p0_casts(t, "Grizzly Bears", &[]);
            p1_casts(t, "Divination", &[]);
            assert_eq!((t.life(P0), t.life(P1), t.life(P2)), lives);
            ruling!(
                "Queen Brahne",
                "The Wizard token's ability resolves before the spell that caused it to trigger."
            );
            t.g.exile_object(c, None);
            let s = pay(t, P0, "Divination");
            let s = t.cast(P0, s).go();
            t.resolve();
            assert_eq!(t.zone(s), Zone::Stack);
            assert_eq!(
                (t.life(P0), t.life(P1), t.life(P2)),
                (lives.0, lives.1 - 1, lives.2 - 1)
            );
            assert!(t.on_battlefield(w));
        }),
        // "Whenever this creature attacks, create a 2/2 red Soldier creature token with
        // firebending 1."
        ("Cruel Administrator", |t, n| {
            cr!("702.189a");
            let c = t.battlefield(P0, n);
            other_attacks(t);
            swing(t, &[(c, pl(P1))]);
            let s = only(t, P0, 1, "2/2 red Soldier creature", &[K::Firebending])[0];
            my_turn(t);
            t.g.players[0].mana_pool.empty();
            declare(t, &[(s, pl(P1))]);
            go_to(t, Step::DeclareAttackers);
            t.resolve_all();
            let red = |t: &TestGame| t.g.player(P0).mana_pool.count(ManaType::R);
            assert_eq!(red(t), 1);
            ruling!("Cruel Administrator", "Mana from firebending abilities isn't lost until you leave combat and go to your second main phase.");
            go_to(t, Step::EndOfCombat);
            assert_eq!(red(t), 1);
            go_to(t, Step::PostcombatMain);
            assert_eq!(red(t), 0);
        }),
        // "{1}{W}{U}: Until end of turn, this land becomes a 2/3 white and blue Bird creature
        // with flying. It's still a land. Whenever this land attacks, create a Map token."
        ("Restless Anchorage", |t, n| {
            let c = t.battlefield(P0, n);
            other_attacks(t);
            for l in ["Plains", "Island", "Wastes"] {
                t.battlefield(P0, l);
            }
            act(t, P0, c, "becomes a 2/3", &[]).unwrap();
            t.resolve_all();
            assert_eq!(t.pt(c), (2, 3));
            swing(t, &[(c, pl(P1))]);
            let m = only(t, P0, 1, MAP, &[])[0];
            jump(t, P0);
            let b = t.named_on_battlefield("Grizzly Bears")[0];
            use_map(t, m, b);
            my_turn(t);
            ruling!("Restless Anchorage", "If this becomes a creature because of an effect other than its own ability, its last ability will still trigger whenever it attacks.");
            p0_casts(t, "Animate Land", &[obj(c)]);
            swing(t, &[(c, pl(P1))]);
            only(t, P0, 1, MAP, &[]);
        }),
        // "Whenever Loki attacks, create a tapped and attacking token that's a copy of
        // another target Villain you control, except it isn't legendary and it's an Illusion
        // in addition to its other types. Sacrifice that token at the beginning of the next
        // end step."
        ("Loki, the Deceiver", |t, n| {
            cr!("115.1", "508.4", "603.7", "707.2", "707.9b");
            let c = t.battlefield(P0, n);
            let g = t.battlefield(P0, "Ghost, Spectral Saboteur");
            let h = t.battlefield(P0, "Madame Hydra");
            t.battlefield(P1, "Ghost, Spectral Saboteur");
            other_attacks(t);
            let life = t.life(P1);
            t.answer_targets(P0, &[obj(g)]);
            declare(t, &[(c, pl(P1))]);
            go_to(t, Step::DeclareAttackers);
            t.resolve_all();
            assert!(exactly(&last_targets(t), &[obj(g), obj(h)]));
            let i = only(
                t,
                P0,
                1,
                "tapped attacking 2/2 blue and black Human Rogue Villain Illusion creature +1 named Ghost, Spectral Saboteur",
                &[K::Flash],
            )[0];
            assert!(t.on_battlefield(g), "the token isn't legendary");
            assert!(t.g.is_attacking(i));
            let hand = t.hand_size(P0);
            go_to(t, Step::PostcombatMain);
            assert_eq!(t.life(P1), life - 6, "4 + 2");
            assert_eq!(t.hand_size(P0), hand + 1, "Villains dealt combat damage");
            assert!(t.on_battlefield(i));
            kept_by_p1(t, i);
            p0_end(t);
            assert_eq!(went_to(t, i), Some(Zone::Graveyard(P0)), "sacrificed");
        }),
        // "Whenever Hanweir attacks, create two 3/2 colorless Eldrazi Horror creature tokens
        // that are tapped and attacking."
        ("Hanweir, the Writhing Township", |t, n| {
            cr!("508.4");
            let c = t.battlefield(P0, n);
            other_attacks(t);
            let life = t.life(P1);
            declare(t, &[(c, pl(P1))]);
            go_to(t, Step::DeclareAttackers);
            t.resolve_all();
            let ts = only(
                t,
                P0,
                2,
                "tapped attacking 3/2 colorless Eldrazi Horror creature",
                &[],
            );
            assert!(ts.iter().all(|x| t.g.is_attacking(*x)));
            go_to(t, Step::EndOfCombat);
            assert_eq!(t.life(P1), life - 13, "7 + 3 + 3");
            my_turn(t);
            assert_eq!(ntok(t, P0), 2, "they stay");
            ruling!(
                "Hanweir, the Writhing Township",
                "the tokens don’t both have to attack the same player, planeswalker, or battle."
            );
            let mut t2 = TestGame::new(3);
            let c = t2.battlefield(P0, n);
            t2.battlefield(P0, "Chandra Nalaar");
            let pw = t2.battlefield(P2, "Chandra Nalaar");
            declare(&mut t2, &[(c, pl(P1))]);
            t2.answer_choose(P0, &[pl(P2)]);
            t2.answer_choose(P0, &[obj(pw)]);
            go_to(&mut t2, Step::DeclareAttackers);
            t2.resolve_all();
            assert!(exactly(&last_offered(&t2), &[pl(P1), pl(P2), obj(pw)]));
            go_to(&mut t2, Step::EndOfCombat);
            assert_eq!((t2.life(P1), t2.life(P2)), (13, 17));
            assert_eq!(t2.counters(pw, "loyalty"), 3);
        }),
        // "Whenever Éomer attacks, if you control a creature with the greatest power among
        // creatures on the battlefield, create a 1/1 white Human Soldier creature token."
        ("Éomer of the Riddermark", |t, n| {
            let c = t.battlefield(P0, n);
            // Not on the battlefield.
            t.graveyard(P0, "Craw Wurm");
            other_attacks(t);
            let human = "1/1 white Human Soldier creature";
            // Tied for the greatest power (5).
            let golem = t.battlefield(P1, "Hexplate Golem");
            swing(t, &[(c, pl(P1))]);
            only(t, P0, 1, human, &[]);
            my_turn(t);
            let wurm = t.battlefield(P1, "Craw Wurm");
            declare(t, &[(c, pl(P1))]);
            go_to(t, Step::DeclareAttackers);
            t.settle();
            assert_eq!(t.stack_len(), 0, "an opponent's has more power");
            my_turn(t);
            // Another creature you control has the greatest power.
            let mine = t.battlefield(P0, "Craw Wurm");
            swing(t, &[(c, pl(P1))]);
            only(t, P0, 2, human, &[]);
            my_turn(t);
            for x in [wurm, golem, mine] {
                t.g.exile_object(x, None);
            }
            // True as it attacks, but not as the ability resolves.
            declare(t, &[(c, pl(P1))]);
            go_to(t, Step::DeclareAttackers);
            t.settle();
            assert_eq!(t.stack_len(), 1, "triggered");
            t.battlefield(P1, "Craw Wurm");
            t.resolve_all();
            assert_eq!(ntok(t, P0), 2, "false on resolution");
        }),
        // "Whenever Rufus Shinra attacks, if you don't control a creature named Darkstar,
        // create Darkstar, a legendary 2/2 white and black Dog creature token."
        ("Rufus Shinra", |t, n| {
            let c = t.battlefield(P0, n);
            other_attacks(t);
            let dog = "legendary 2/2 white and black Dog creature named Darkstar";
            swing(t, &[(c, pl(P1))]);
            let d = only(t, P0, 1, dog, &[])[0];
            my_turn(t);
            // An opponent controls Darkstar, or yours isn't a creature: another is created.
            for (p, aura) in [(P1, "Control Magic"), (P0, "One with the Stars")] {
                let mut f = fork(t);
                let a = f.battlefield(p, aura);
                attach(&mut f, a, d);
                assert_eq!(f.obj_now(d).is_creature(), p == P1);
                assert_eq!(f.obj_now(d).chars.name, "Darkstar");
                swing(&mut f, &[(c, pl(P1))]);
                assert_eq!(created(&f), 1, "{aura}");
            }
            declare(t, &[(c, pl(P1))]);
            go_to(t, Step::DeclareAttackers);
            t.settle();
            assert_eq!(t.stack_len(), 0, "you control Darkstar");
            kill(t, d);
            my_turn(t);
            // True as it attacks, but not as the ability resolves: a copy of it (Strionic
            // Resonator) resolves first.
            let sr = t.battlefield(P0, "Strionic Resonator");
            t.lands(P0, "Wastes", 2);
            declare(t, &[(c, pl(P1))]);
            go_to(t, Step::DeclareAttackers);
            t.settle();
            assert_eq!(t.stack_len(), 1, "triggered");
            let tr = t.g.stack[0];
            act(t, P0, sr, "copy target triggered ability", &[obj(tr)]).unwrap();
            t.resolve();
            t.resolve();
            only(t, P0, 1, dog, &[]);
            assert_eq!(t.stack_len(), 1, "the original is still on the stack");
            t.resolve_all();
            assert_eq!((ntok(t, P0), departures(t)), (1, 0), "false on resolution");
        }),
        // "Eternity Gate — Whenever this Vehicle attacks, mill three cards. For each creature
        // card milled this way, create a 2/2 black Necron Warrior artifact creature token.
        // Crew 4"
        ("Necron Monolith", |t, n| {
            cr!("701.17a");
            let c = t.battlefield(P0, n);
            let w = t.battlefield(P0, "Craw Wurm");
            other_attacks(t);
            assert_eq!(t.graveyard_size(P0), 0);
            // The fourth card down isn't milled.
            let cs =
                ["Craw Wurm", "Memnite", "Forest", "Grizzly Bears"].map(|x| t.library_top(P0, x));
            crew(t, c, &[w]);
            swing(t, &[(c, pl(P1))]);
            assert_eq!(t.graveyard_size(P0), 3);
            assert!(!t.g.player(P0).graveyard.contains(&t.g.current(cs[0])));
            only(t, P0, 2, "2/2 black Necron Warrior artifact creature", &[]);
            my_turn(t);
            for x in ["Grizzly Bears", "Forest", "Sol Ring"] {
                t.library_top(P0, x);
            }
            crew(t, c, &[w]);
            swing(t, &[(c, pl(P1))]);
            only(t, P0, 3, "2/2 black Necron Warrior artifact creature", &[]);
            assert_eq!((t.graveyard_size(P0), t.graveyard_size(P1)), (6, 0));
        }),
        // "Whenever this creature attacks, mill two cards. For each creature card milled this
        // way, create a 1/1 green Saproling creature token."
        ("Tribune of Rot", |t, n| {
            cr!("701.17a");
            let c = t.battlefield(P0, n);
            other_attacks(t);
            let mut size = 0;
            for (top, total) in [
                (["Craw Wurm", "Forest", "Grizzly Bears"], 1),
                (["Forest", "Memnite", "Grizzly Bears"], 3),
                (["Craw Wurm", "Sol Ring", "Forest"], 3),
            ] {
                for x in top {
                    t.library_top(P0, x);
                }
                swing(t, &[(c, pl(P1))]);
                size += 2;
                assert_eq!((t.graveyard_size(P0), t.graveyard_size(P1)), (size, 0));
                only(t, P0, total, "1/1 green Saproling creature", &[]);
                // The third card is drawn, or put aside.
                my_turn(t);
            }
        }),
        // "Whenever this creature attacks, you may pay 1 life. If you do, create a Treasure
        // token."
        ("Zhentarim Bandit", |t, n| {
            cr!("118.12", "603.5");
            let c = t.battlefield(P0, n);
            other_attacks(t);
            assert_eq!(yn(t), 0);
            t.answer_yes(P0, true);
            swing(t, &[(c, pl(P1))]);
            assert_eq!(t.life(P0), 19);
            let ts = treasures(t, P0, 1);
            spend_treasure(t, ts[0]);
            my_turn(t);
            t.answer_yes(P0, false);
            swing(t, &[(c, pl(P1))]);
            assert_eq!((yn(t), t.life(P0), ntok(t, P0)), (2, 19, 0), "declined");
        }),
    ]);
}
