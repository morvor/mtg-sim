//! verified-gap-2 (chunk D): activated abilities of cards in a graveyard that return the
//! card itself to its owner's hand (or the battlefield), and Recurring Nightmare. Each row
//! checks the card ends where the text says (a new object, CR 400.7), that the ability
//! can't be activated from anywhere but the graveyard where it matters, each cost's filter
//! and each activation condition, refused with a control activation that differs only in
//! it.

use super::vg2d_common::*;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn vg2d_return_self_from_graveyard() {
    cr!("602.2", "113.6m", "400.7");
    let rows: &[Row] = &[
        ("Skarrgan Firebird", || {
            // "{R}{R}{R}: Return this card from your graveyard to your hand. Activate only
            // if an opponent was dealt damage this turn."
            ruling!(
                "Skarrgan Firebird",
                "even if you didn't control that source"
            );
            let mut t = TestGame::new(2);
            let s = t.graveyard(P0, "Skarrgan Firebird");
            pay(&mut t, P0, "RRR");
            let mine = t.battlefield(P0, "Prodigal Sorcerer");
            let theirs = t.battlefield(P1, "Prodigal Sorcerer");
            assert!(
                refused(&mut t, P0, s, "return ~ from your graveyard", &[]),
                "no damage"
            );
            hit(&mut t, mine, pl(P0), 1);
            assert!(
                refused(&mut t, P0, s, "return ~ from your graveyard", &[]),
                "P0 was dealt damage, not an opponent"
            );
            hit(&mut t, theirs, pl(P1), 1);
            run(&mut t, P0, s, "return ~ from your graveyard", &[]);
            in_hand_of(&t, s, P0);
            // "This turn": not the next turn.
            let mut t = TestGame::new(2);
            let s = t.graveyard(P0, "Skarrgan Firebird");
            pay(&mut t, P0, "RRR");
            let theirs = t.battlefield(P1, "Prodigal Sorcerer");
            hit(&mut t, theirs, pl(P1), 1);
            p0_next_main(&mut t);
            assert!(
                refused(&mut t, P0, s, "return ~ from your graveyard", &[]),
                "P1 was dealt damage last turn"
            );
        }),
        ("Gollum the Abandoned", || {
            // "{2}, Sacrifice an artifact or creature: Return this card from your graveyard
            // to your hand. Activate only as a sorcery." Each, in its own game.
            for creature in [false, true] {
                let mut t = TestGame::new(2);
                let s = t.graveyard(P0, "Gollum the Abandoned");
                pay(&mut t, P0, "2");
                let stone = t.battlefield(P0, "Mind Stone");
                let bear = t.battlefield(P0, "Grizzly Bears");
                let anthem = t.battlefield(P0, "Glorious Anthem");
                let theirs = t.battlefield(P1, "Grizzly Bears");
                let fodder = if creature { bear } else { stone };
                p1_turn(&mut t);
                choose(&mut t, P0, &[fodder]);
                assert!(
                    refused(&mut t, P0, s, "return ~ from your graveyard", &[]),
                    "only as a sorcery"
                );
                p0_main(&mut t);
                choose(&mut t, P0, &[fodder]);
                run(&mut t, P0, s, "return ~ from your graveyard", &[]);
                chose_among(&t, fodder, &[stone, bear], &[anthem, theirs]);
                in_hand_of(&t, s, P0);
                in_yard(&t, fodder, P0);
            }
        }),
        ("Evershrike's Gift", || {
            // "{1}{W}, Blight 2: Return this card from your graveyard to your hand.
            // Activate only as a sorcery." (Blight 2: put two -1/-1 counters on a creature
            // you control.)
            ruling!(
                "Evershrike's Gift",
                "If you can't place -1/-1 counters on any creatures you control"
            );
            ruling!(
                "Evershrike's Gift",
                "doesn't have to have enough toughness to survive the process"
            );
            ruling!(
                "Evershrike's Gift",
                "All of the -1/-1 counters must be put on a single creature."
            );
            let mut t = TestGame::new(2);
            let s = t.graveyard(P0, "Evershrike's Gift");
            pay(&mut t, P0, "1W");
            let theirs = t.battlefield(P1, "Hill Giant");
            assert!(
                refused(&mut t, P0, s, "return ~ from your graveyard", &[]),
                "no creature of P0's to blight"
            );
            let elf = t.battlefield(P0, "Llanowar Elves");
            let giant = t.battlefield(P0, "Hill Giant");
            p1_turn(&mut t);
            choose(&mut t, P0, &[elf]);
            assert!(
                refused(&mut t, P0, s, "return ~ from your graveyard", &[]),
                "only as a sorcery"
            );
            p0_main(&mut t);
            choose(&mut t, P0, &[elf]);
            run(&mut t, P0, s, "return ~ from your graveyard", &[]);
            chose_among(&t, elf, &[elf, giant], &[theirs]);
            in_hand_of(&t, s, P0);
            in_yard(&t, elf, P0);
            no_counters(&t, &[giant, theirs]);
        }),
        ("Repeating Barrage", || {
            // "Raid — {3}{R}{R}: Return this card from your graveyard to your hand.
            // Activate only if you attacked this turn." The attacker is gone by then.
            ruling!(
                "Repeating Barrage",
                "That creature doesn't have to still be on the battlefield."
            );
            let mut t = TestGame::new(2);
            let s = t.graveyard(P0, "Repeating Barrage");
            pay(&mut t, P0, "3RR");
            let bear = t.battlefield(P0, "Grizzly Bears");
            let pinger = t.battlefield(P1, "Prodigal Sorcerer");
            assert!(
                refused(&mut t, P0, s, "return ~ from your graveyard", &[]),
                "P0 hasn't attacked"
            );
            attacking(&mut t, &[bear]);
            hit(&mut t, pinger, ob(bear), 2);
            assert!(!t.on_battlefield(bear));
            run(&mut t, P0, s, "return ~ from your graveyard", &[]);
            in_hand_of(&t, s, P0);
            // "This turn": not the next turn.
            let mut t = TestGame::new(2);
            let s = t.graveyard(P0, "Repeating Barrage");
            pay(&mut t, P0, "3RR");
            let bear = t.battlefield(P0, "Grizzly Bears");
            attacking(&mut t, &[bear]);
            p0_next_main(&mut t);
            assert!(
                refused(&mut t, P0, s, "return ~ from your graveyard", &[]),
                "P0 attacked last turn"
            );
        }),
        ("Phantasmagorian", || {
            // "Discard three cards: Return this card from your graveyard to your hand."
            let mut t = TestGame::new(2);
            let s = t.graveyard(P0, "Phantasmagorian");
            let cards = in_hand(&mut t, P0, &["Lightning Bolt", "Forest"]);
            assert!(
                refused(&mut t, P0, s, "return ~ from your graveyard", &[]),
                "two cards in hand"
            );
            let third = t.hand(P0, "Divination");
            run(&mut t, P0, s, "return ~ from your graveyard", &[]);
            in_hand_of(&t, s, P0);
            in_yard(&t, cards[0], P0);
            in_yard(&t, cards[1], P0);
            in_yard(&t, third, P0);
            hands(&t, &[1, 0]);
        }),
        ("Kraul Swarm", || {
            // "{2}{B}, Discard a creature card: Return this card from your graveyard to
            // your hand."
            let mut t = TestGame::new(2);
            let s = t.graveyard(P0, "Kraul Swarm");
            pay(&mut t, P0, "2B");
            let bolt = t.hand(P0, "Lightning Bolt");
            assert!(
                refused(&mut t, P0, s, "return ~ from your graveyard", &[]),
                "no creature card in hand"
            );
            let bear = t.hand(P0, "Grizzly Bears");
            run(&mut t, P0, s, "return ~ from your graveyard", &[]);
            in_hand_of(&t, s, P0);
            in_yard(&t, bear, P0);
            in_hand_of(&t, bolt, P0);
        }),
        ("Undead Gladiator", || {
            // "{1}{B}, Discard a card: Return this card from your graveyard to your hand.
            // Activate only during your upkeep."
            ruling!(
                "Undead Gladiator",
                "can only be activated while this card is in your graveyard"
            );
            let mut t = TestGame::new(2);
            let on_bf = t.battlefield(P0, "Undead Gladiator");
            let s = t.graveyard(P0, "Undead Gladiator");
            pay(&mut t, P0, "1B1B");
            let c = t.hand(P0, "Lightning Bolt");
            t.hand(P0, "Forest");
            assert!(
                refused(&mut t, P0, s, "return ~ from your graveyard", &[]),
                "P0's main phase"
            );
            t.set_step(P1, Step::Upkeep);
            assert!(
                refused(&mut t, P0, s, "return ~ from your graveyard", &[]),
                "P1's upkeep"
            );
            t.set_step(P0, Step::Upkeep);
            assert!(
                refused(&mut t, P0, on_bf, "return ~ from your graveyard", &[]),
                "on the battlefield"
            );
            choose(&mut t, P0, &[c]);
            run(&mut t, P0, s, "return ~ from your graveyard", &[]);
            in_hand_of(&t, s, P0);
            in_yard(&t, c, P0);
            kept(&t, &[on_bf]);
        }),
        ("Eldrazi Ravager", || {
            // "Sacrifice two Eldrazi: Return this card from your graveyard to your hand."
            let mut t = TestGame::new(2);
            let s = t.graveyard(P0, "Eldrazi Ravager");
            let a = t.battlefield(P0, "Ulamog's Crusher");
            let bear = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Ulamog's Crusher");
            assert!(
                refused(&mut t, P0, s, "return ~ from your graveyard", &[]),
                "one Eldrazi"
            );
            let b = token(&mut t, P0, "Eldrazi Scion");
            choose(&mut t, P0, &[a, b]);
            run(&mut t, P0, s, "return ~ from your graveyard", &[]);
            chose_among(&t, a, &[a, b], &[bear, theirs]);
            in_hand_of(&t, s, P0);
            in_yard(&t, a, P0);
            token_gone(&t, b);
            kept(&t, &[bear, theirs]);
        }),
        ("Dutiful Griffin", || {
            // "{2}{W}, Sacrifice two enchantments: Return this card from your graveyard to
            // your hand."
            let mut t = TestGame::new(2);
            let s = t.graveyard(P0, "Dutiful Griffin");
            pay(&mut t, P0, "2W");
            let a = t.battlefield(P0, "Glorious Anthem");
            let stone = t.battlefield(P0, "Mind Stone");
            let theirs = t.battlefield(P1, "Glorious Anthem");
            assert!(
                refused(&mut t, P0, s, "return ~ from your graveyard", &[]),
                "one enchantment"
            );
            let b = t.battlefield(P0, "Pacifism");
            choose(&mut t, P0, &[a, b]);
            run(&mut t, P0, s, "return ~ from your graveyard", &[]);
            chose_among(&t, a, &[a, b], &[stone, theirs]);
            in_hand_of(&t, s, P0);
            in_yard(&t, a, P0);
            in_yard(&t, b, P0);
        }),
        ("Summoned Dromedary", || {
            // "{1}{W}: Return this card from your graveyard to your hand. Activate only as
            // a sorcery."
            let mut t = TestGame::new(2);
            let s = t.graveyard(P0, "Summoned Dromedary");
            pay(&mut t, P0, "1W");
            p1_turn(&mut t);
            assert!(
                refused(&mut t, P0, s, "return ~ from your graveyard", &[]),
                "only as a sorcery"
            );
            p0_main(&mut t);
            run(&mut t, P0, s, "return ~ from your graveyard", &[]);
            in_hand_of(&t, s, P0);
        }),
        ("Gutterbones", || {
            // "{1}{B}: Return this card from your graveyard to your hand. Activate only
            // during your turn and only if an opponent lost life this turn."
            ruling!(
                "Gutterbones",
                "Damage dealt to a player causes that player to lose that much life."
            );
            let mut t = TestGame::new(2);
            let s = t.graveyard(P0, "Gutterbones");
            pay(&mut t, P0, "1B");
            let pinger = t.battlefield(P0, "Prodigal Sorcerer");
            assert!(
                refused(&mut t, P0, s, "return ~ from your graveyard", &[]),
                "nobody lost life"
            );
            hit(&mut t, pinger, pl(P0), 1);
            assert!(
                refused(&mut t, P0, s, "return ~ from your graveyard", &[]),
                "P0 lost life, not an opponent"
            );
            hit(&mut t, pinger, pl(P1), 1);
            p1_turn(&mut t);
            assert!(
                refused(&mut t, P0, s, "return ~ from your graveyard", &[]),
                "not P0's turn"
            );
            p0_main(&mut t);
            run(&mut t, P0, s, "return ~ from your graveyard", &[]);
            in_hand_of(&t, s, P0);
            // "This turn": not the next turn.
            let mut t = TestGame::new(2);
            let s = t.graveyard(P0, "Gutterbones");
            pay(&mut t, P0, "1B");
            let pinger = t.battlefield(P0, "Prodigal Sorcerer");
            hit(&mut t, pinger, pl(P1), 1);
            p0_next_main(&mut t);
            assert!(
                refused(&mut t, P0, s, "return ~ from your graveyard", &[]),
                "P1 lost life last turn"
            );
        }),
        ("Blessed Ghoul", || {
            // "{2}{W/B}: Return this card from your graveyard to your hand."
            let mut t = TestGame::new(2);
            let s = t.graveyard(P0, "Blessed Ghoul");
            let on_bf = t.battlefield(P0, "Blessed Ghoul");
            pay(&mut t, P0, "2B");
            assert!(
                refused(&mut t, P0, on_bf, "return ~ from your graveyard", &[]),
                "on the battlefield"
            );
            run(&mut t, P0, s, "return ~ from your graveyard", &[]);
            in_hand_of(&t, s, P0);
            assert_eq!(untapped_lands(&t, P0), 0);
        }),
        ("Vivien's Jaguar", || {
            // "{2}{G}: Return this card from your graveyard to your hand. Activate only if
            // you control a Vivien planeswalker."
            let mut t = TestGame::new(2);
            let s = t.graveyard(P0, "Vivien's Jaguar");
            pay(&mut t, P0, "2G");
            t.battlefield(P0, "Nissa, Ascended Animist");
            t.battlefield(P1, "Vivien Reid");
            assert!(
                refused(&mut t, P0, s, "return ~ from your graveyard", &[]),
                "P0's planeswalker isn't a Vivien; P1's Vivien isn't P0's"
            );
            t.battlefield(P0, "Vivien Reid");
            run(&mut t, P0, s, "return ~ from your graveyard", &[]);
            in_hand_of(&t, s, P0);
        }),
        ("Gilded Assault Cart", || {
            // "Sacrifice two Treasures: Return this card from your graveyard to your hand."
            let mut t = TestGame::new(2);
            let s = t.graveyard(P0, "Gilded Assault Cart");
            let a = predef(&mut t, P0, "Treasure");
            let food = predef(&mut t, P0, "Food");
            let theirs = predef(&mut t, P1, "Treasure");
            assert!(
                refused(&mut t, P0, s, "return ~ from your graveyard", &[]),
                "one Treasure"
            );
            let b = predef(&mut t, P0, "Treasure");
            choose(&mut t, P0, &[a, b]);
            run(&mut t, P0, s, "return ~ from your graveyard", &[]);
            chose_among(&t, a, &[a, b], &[food, theirs]);
            in_hand_of(&t, s, P0);
            token_gone(&t, a);
            token_gone(&t, b);
            kept(&t, &[food, theirs]);
        }),
        ("Deathless Behemoth", || {
            // "Sacrifice two Eldrazi Scions: Return this card from your graveyard to your
            // hand. Activate only as a sorcery."
            let mut t = TestGame::new(2);
            let s = t.graveyard(P0, "Deathless Behemoth");
            let a = token(&mut t, P0, "Eldrazi Scion");
            let spawn = token(&mut t, P0, "Eldrazi Spawn");
            let crusher = t.battlefield(P0, "Ulamog's Crusher");
            assert!(
                refused(&mut t, P0, s, "return ~ from your graveyard", &[]),
                "one Eldrazi Scion"
            );
            let b = token(&mut t, P0, "Eldrazi Scion");
            p1_turn(&mut t);
            choose(&mut t, P0, &[a, b]);
            assert!(
                refused(&mut t, P0, s, "return ~ from your graveyard", &[]),
                "only as a sorcery"
            );
            p0_main(&mut t);
            choose(&mut t, P0, &[a, b]);
            run(&mut t, P0, s, "return ~ from your graveyard", &[]);
            chose_among(&t, a, &[a, b], &[spawn, crusher]);
            in_hand_of(&t, s, P0);
            token_gone(&t, a);
            token_gone(&t, b);
            kept(&t, &[spawn, crusher]);
        }),
        ("Brackish Trudge", || {
            // "{1}{B}: Return this card from your graveyard to your hand. Activate only if
            // you gained life this turn."
            let mut t = TestGame::new(2);
            let s = t.graveyard(P0, "Brackish Trudge");
            pay(&mut t, P0, "1B");
            assert!(
                refused(&mut t, P0, s, "return ~ from your graveyard", &[]),
                "no life gained"
            );
            t.g.gain_life(P1, 2);
            t.g.flush_events();
            assert!(
                refused(&mut t, P0, s, "return ~ from your graveyard", &[]),
                "an opponent gained life"
            );
            t.g.gain_life(P0, 2);
            t.g.flush_events();
            run(&mut t, P0, s, "return ~ from your graveyard", &[]);
            in_hand_of(&t, s, P0);
            // "This turn": not the next turn.
            let mut t = TestGame::new(2);
            let s = t.graveyard(P0, "Brackish Trudge");
            pay(&mut t, P0, "1B");
            t.g.gain_life(P0, 2);
            t.g.flush_events();
            p0_next_main(&mut t);
            assert!(
                refused(&mut t, P0, s, "return ~ from your graveyard", &[]),
                "P0 gained life last turn"
            );
        }),
        ("Dread Wanderer", || {
            // "This creature enters tapped." / "{2}{B}: Return this card from your
            // graveyard to the battlefield. Activate only as a sorcery and only if you
            // have one or fewer cards in hand."
            let mut t = TestGame::new(2);
            let s = t.graveyard(P0, "Dread Wanderer");
            pay(&mut t, P0, "2B");
            in_hand(&mut t, P0, &["Lightning Bolt", "Forest"]);
            assert!(
                refused(&mut t, P0, s, "return ~ from your graveyard", &[]),
                "two cards in hand"
            );
            let mut t = TestGame::new(2);
            let s = t.graveyard(P0, "Dread Wanderer");
            pay(&mut t, P0, "2B");
            t.hand(P0, "Lightning Bolt");
            p1_turn(&mut t);
            assert!(
                refused(&mut t, P0, s, "return ~ from your graveyard", &[]),
                "only as a sorcery"
            );
            p0_main(&mut t);
            run(&mut t, P0, s, "return ~ from your graveyard", &[]);
            assert!(t.on_battlefield(s));
            assert_eq!(t.obj_now(s).controller, P0);
            assert!(is_tapped(&t, s), "it enters tapped");
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2d_recurring_nightmare() {
    cr!("602.2", "602.5d", "400.7");
    let rows: &[Row] = &[("Recurring Nightmare", || {
        // "Sacrifice a creature, Return this enchantment to its owner's hand: Return
        // target creature card from your graveyard to the battlefield. Activate only as a
        // sorcery."
        let mut t = TestGame::new(2);
        let s = t.battlefield(P0, "Recurring Nightmare");
        let fodder = t.battlefield(P0, "Grizzly Bears");
        let stone = t.battlefield(P0, "Mind Stone");
        let card = t.graveyard(P0, "Craw Wurm");
        let bolt = t.graveyard(P0, "Lightning Bolt");
        let theirs = t.graveyard(P1, "Craw Wurm");
        p1_turn(&mut t);
        choose(&mut t, P0, &[fodder]);
        assert!(
            refused(&mut t, P0, s, "to the battlefield", &[ob(card)]),
            "only as a sorcery"
        );
        p0_main(&mut t);
        choose(&mut t, P0, &[fodder]);
        act(&mut t, P0, s, "to the battlefield", &[ob(card)]).expect("activating");
        offers(&t, P0, &[card], &[bolt, theirs]);
        chose_among(&t, fodder, &[fodder], &[stone]);
        in_hand_of(&t, s, P0);
        in_yard(&t, fodder, P0);
        t.resolve_all();
        assert!(t.on_battlefield(card));
        assert_eq!(t.obj_now(card).controller, P0);
        assert!(!is_tapped(&t, card));
        in_yard(&t, bolt, P0);
        in_yard(&t, theirs, P1);
    })];
    run_rows(rows);
}
