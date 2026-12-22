//! verified-gap-2 (chunk C): activated abilities that create tokens, last part: X tokens,
//! named tokens with abilities, coin flips and dice, emblems, and activation conditions.
//! Each row checks every token's full characteristics the text gives, that its abilities
//! work, and a decoy for each target restriction, cost filter and activation restriction.

use super::structure_seed_common::go_to;
use super::vg2c_common::*;
use mtg_engine::events::Event;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

use Color::{Black, Blue, Green, Red, White};

#[test]
fn vg2c_tokens_7() {
    cr!("602.2", "111.1", "111.4", "111.10a");
    let rows: &[Row] = &[
        ("Vulshok Factory", || {
            // "{2}{R}, {T}, Sacrifice this artifact: Create an X/X colorless Golem artifact
            // creature token with haste, where X is the number of charge counters on
            // Vulshok Factory. Activate only as a sorcery."
            let mut t = TestGame::new(2);
            let s = with_counters(&mut t, P0, "Vulshok Factory", "charge", 3);
            add_counters(&mut t, s, "+1/+1", 1);
            pay(&mut t, P0, "2R");
            p1_turn(&mut t);
            assert!(refused(&mut t, P0, s, "x/x", &[]), "only as a sorcery");
            p0_main(&mut t);
            run(&mut t, P0, s, "x/x", &[]);
            made1(
                &t,
                P0,
                &art_creature("Golem Token", (3, 3), &["Golem"], &[K::Haste]),
            );
        }),
        ("Goldmeadow Lookout", || {
            // "{W}, {T}, Discard a card: Create a 1/1 white Kithkin Soldier creature token
            // named Goldmeadow Harrier. It has "{W}, {T}: Tap target creature.""
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Goldmeadow Lookout");
            pay(&mut t, P0, "W");
            assert!(
                refused(&mut t, P0, s, "goldmeadow harrier", &[]),
                "no card to discard"
            );
            t.hand(P0, "Shock");
            run(&mut t, P0, s, "goldmeadow harrier", &[]);
            let tok = made1(
                &t,
                P0,
                &creature(
                    "Goldmeadow Harrier",
                    (1, 1),
                    &[White],
                    &["Kithkin", "Soldier"],
                    &[],
                ),
            );
            let c = t.battlefield(P1, "Hill Giant");
            let art = t.battlefield(P1, "Bonesplitter");
            p0_next_main(&mut t);
            pay(&mut t, P0, "W");
            run(&mut t, P0, tok, "tap target creature", &[ob(c)]);
            offers(&t, P0, &[c], &[art]);
            assert!(is_tapped(&t, c));
            assert!(!is_tapped(&t, art));
        }),
        ("Hiveheart Shaman", || {
            // "{5}{G}: Create a 1/1 green Insect creature token. Put X +1/+1 counters on
            // it, where X is the number of basic land types among lands you control.
            // Activate only as a sorcery."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Hiveheart Shaman");
            pay(&mut t, P0, "5G");
            t.battlefield(P0, "Island");
            t.battlefield(P0, "Forest");
            t.battlefield(P1, "Swamp");
            p1_turn(&mut t);
            assert!(refused(&mut t, P0, s, "insect", &[]), "only as a sorcery");
            p0_main(&mut t);
            run(&mut t, P0, s, "insect", &[]);
            // Forest and Island (Wastes has no basic land type; the Swamp isn't yours).
            let tok = made1(
                &t,
                P0,
                &creature("Insect Token", (3, 3), &[Green], &["Insect"], &[]),
            );
            has_counters(&t, tok, &[("+1/+1", 2)]);
        }),
        ("The Gold Saucer", || {
            // "{2}, {T}: Flip a coin. If you win the flip, create a Treasure token."
            let mut seen = (false, false);
            for seed in 0..40 {
                let mut t = TestGame::with_config(
                    2,
                    GameConfig {
                        seed,
                        ..Default::default()
                    },
                );
                let s = t.battlefield(P0, "The Gold Saucer");
                pay(&mut t, P0, "2");
                run(&mut t, P0, s, "flip a coin", &[]);
                let won: Vec<bool> =
                    t.g.turn_events
                        .iter()
                        .filter_map(|e| match e {
                            Event::CoinFlipped { player, won, .. } if *player == P0 => Some(*won),
                            _ => None,
                        })
                        .collect();
                assert_eq!(won.len(), 1, "one flip");
                if won[0] {
                    let tok = made1(&t, P0, &TREASURE);
                    treasure_works(&mut t, P0, tok);
                    seen.0 = true;
                } else {
                    assert!(toks(&t, P0).is_empty(), "lost: no Treasure");
                    seen.1 = true;
                }
                if seen.0 && seen.1 {
                    break;
                }
            }
            assert_eq!(seen, (true, true), "both results seen");
        }),
        ("Gnottvold Slumbermound", || {
            // "{3}{R}{G}{G}, {T}, Sacrifice this land: Destroy target land. Create a 4/4
            // green Troll Warrior creature token with trample."
            ruling!(
                "Gnottvold Slumbermound",
                "You won’t create a Troll Warrior creature token."
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Gnottvold Slumbermound");
            pay(&mut t, P0, "3RGG");
            let l = t.battlefield(P1, "Forest");
            let c = t.battlefield(P1, "Grizzly Bears");
            run(&mut t, P0, s, "troll warrior", &[ob(l)]);
            offers(&t, P0, &[l], &[c]);
            assert!(!t.on_battlefield(l) && !t.on_battlefield(s));
            made1(
                &t,
                P0,
                &creature(
                    "Troll Warrior Token",
                    (4, 4),
                    &[Green],
                    &["Troll", "Warrior"],
                    &[K::Trample],
                ),
            );
            // The target gone before it resolves: no token.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Gnottvold Slumbermound");
            pay(&mut t, P0, "3RGG");
            let l = t.battlefield(P1, "Forest");
            act(&mut t, P0, s, "troll warrior", &[ob(l)]).expect("activating");
            t.g.destroy(l, None);
            t.resolve_all();
            assert!(toks(&t, P0).is_empty(), "the ability doesn't resolve");
        }),
        ("Pegasus Refuge", || {
            // "{2}, Discard a card: Create a 1/1 white Pegasus creature token with flying."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Pegasus Refuge");
            pay(&mut t, P0, "2");
            assert!(refused(&mut t, P0, s, "pegasus", &[]), "no card to discard");
            let c = t.hand(P0, "Shock");
            run(&mut t, P0, s, "pegasus", &[]);
            assert!(now_in(&t, c, Zone::Graveyard(P0)));
            made1(
                &t,
                P0,
                &creature(
                    "Pegasus Token",
                    (1, 1),
                    &[White],
                    &["Pegasus"],
                    &[K::Flying],
                ),
            );
        }),
        ("Tibalt, Rakish Instigator", || {
            // "−2: Create a 1/1 red Devil creature token with "When this token dies, it
            // deals 1 damage to any target.""
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Tibalt, Rakish Instigator");
            run(&mut t, P0, s, "devil", &[]);
            let tok = made1(
                &t,
                P0,
                &creature("Devil Token", (1, 1), &[Red], &["Devil"], &[]),
            );
            assert_eq!(t.counters(s, "loyalty"), 3);
            let g = t.battlefield(P1, "Grizzly Bears");
            t.answer_targets(P0, &[ob(g)]);
            t.g.destroy(tok, None);
            t.resolve_all();
            assert_eq!(marked(&t, g), 1);
        }),
        ("Voice of the Woods", || {
            // "Tap five untapped Elves you control: Create a 7/7 green Elemental creature
            // token with trample."
            ruling!("Voice of the Woods", "(including this creature)");
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Voice of the Woods");
            let mut elves: Vec<ObjectId> =
                (0..3).map(|_| t.battlefield(P0, "Elvish Ranger")).collect();
            let tapped = t.battlefield(P0, "Elvish Ranger");
            t.g.tap(tapped);
            let bear = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Elvish Ranger");
            assert!(refused(&mut t, P0, s, "7/7", &[]), "four untapped Elves");
            elves.push(t.battlefield_sick(P0, "Grizzled Outrider"));
            elves.push(s);
            choose(&mut t, P0, &elves);
            run(&mut t, P0, s, "7/7", &[]);
            chose_among(&t, s, &elves, &[tapped, bear, theirs]);
            assert!(all_tapped(&t, &elves));
            made1(
                &t,
                P0,
                &creature(
                    "Elemental Token",
                    (7, 7),
                    &[Green],
                    &["Elemental"],
                    &[K::Trample],
                ),
            );
        }),
        ("Kessig Wolfrider", || {
            // "{2}{R}, {T}, Exile three cards from your graveyard: Create a 3/2 red Wolf
            // creature token."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Kessig Wolfrider");
            pay(&mut t, P0, "2R");
            let a = t.graveyard(P0, "Shock");
            let b = t.graveyard(P0, "Opt");
            let theirs = t.graveyard(P1, "Opt");
            assert!(
                refused(&mut t, P0, s, "wolf", &[]),
                "two cards in your graveyard"
            );
            let c = t.graveyard(P0, "Grizzly Bears");
            choose(&mut t, P0, &[a, b, c]);
            run(&mut t, P0, s, "wolf", &[]);
            chose_among(&t, a, &[a, b, c], &[theirs]);
            all_in(&t, &[a, b, c], Zone::Exile);
            made1(
                &t,
                P0,
                &creature("Wolf Token", (3, 2), &[Red], &["Wolf"], &[]),
            );
        }),
        ("Pestilent Cauldron // Restorative Burst", || {
            // "{T}, Discard a card: Create a 1/1 black and green Pest creature token with
            // "When this token dies, you gain 1 life.""
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Pestilent Cauldron");
            assert!(refused(&mut t, P0, s, "pest", &[]), "no card to discard");
            t.hand(P0, "Shock");
            run(&mut t, P0, s, "pest", &[]);
            let tok = made1(
                &t,
                P0,
                &creature("Pest Token", (1, 1), &[Black, Green], &["Pest"], &[]),
            );
            t.g.destroy(tok, None);
            t.resolve_all();
            lives(&t, &[21, 20]);
        }),
        ("Xerex Strobe-Knight", || {
            // "{T}: Create a 2/2 white and blue Knight creature token with vigilance.
            // Activate only if you've cast two or more spells this turn."
            ruling!("Xerex Strobe-Knight", "It doesn't matter if those spells resolved, didn't resolve, were countered, or are still on the stack.");
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Xerex Strobe-Knight");
            pay(&mut t, P0, "RR");
            let a = t.hand(P0, "Shock");
            t.cast(P0, a).target(pl(P1)).go();
            t.set_step(P1, Step::PrecombatMain);
            t.lands(P1, "Mountain", 1);
            let theirs = t.hand(P1, "Shock");
            t.cast(P1, theirs).target(pl(P0)).go();
            t.resolve_all();
            p0_main(&mut t);
            assert!(refused(&mut t, P0, s, "knight", &[]), "one spell of yours");
            let b = t.hand(P0, "Shock");
            t.cast(P0, b).target(pl(P1)).go();
            assert_eq!(t.stack_len(), 1, "still on the stack");
            run(&mut t, P0, s, "knight", &[]);
            made1(
                &t,
                P0,
                &creature(
                    "Knight Token",
                    (2, 2),
                    &[White, Blue],
                    &["Knight"],
                    &[K::Vigilance],
                ),
            );
        }),
        ("Conversion Chamber", || {
            // "{2}, {T}, Remove a charge counter from this artifact: Create a 3/3 colorless
            // Phyrexian Golem artifact creature token."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Conversion Chamber");
            pay(&mut t, P0, "2");
            assert!(
                refused(&mut t, P0, s, "phyrexian golem", &[]),
                "no charge counter"
            );
            add_counters(&mut t, s, "charge", 2);
            run(&mut t, P0, s, "phyrexian golem", &[]);
            has_counters(&t, s, &[("charge", 1)]);
            made1(
                &t,
                P0,
                &art_creature(
                    "Phyrexian Golem Token",
                    (3, 3),
                    &["Phyrexian", "Golem"],
                    &[],
                ),
            );
        }),
        ("Sokenzan, Crucible of Defiance", || {
            // "Channel — {3}{R}, Discard this card: Create two 1/1 colorless Spirit
            // creature tokens. They gain haste until end of turn. This ability costs {1}
            // less to activate for each legendary creature you control."
            ruling!(
                "Sokenzan, Crucible of Defiance",
                "Discarding the card is part of the cost to activate a channel ability."
            );
            let mut t = TestGame::new(2);
            let s = t.hand(P0, "Sokenzan, Crucible of Defiance");
            t.battlefield(P0, "Ant-Man, Scott Lang");
            t.battlefield(P1, "Ant-Man, Scott Lang");
            t.battlefield(P1, "The Whizzer, Classic Speedster");
            t.battlefield(P0, "Grizzly Bears");
            pay(&mut t, P0, "1R");
            assert!(
                refused(&mut t, P0, s, "spirit", &[]),
                "{{2}}{{R}} with one legendary creature"
            );
            pay(&mut t, P0, "1");
            act(&mut t, P0, s, "spirit", &[]).expect("activating");
            assert!(now_in(&t, s, Zone::Graveyard(P0)), "discarded as a cost");
            t.resolve_all();
            let ts = made(
                &t,
                P0,
                2,
                &creature("Spirit Token", (1, 1), &[], &["Spirit"], &[K::Haste]),
            );
            next_turn(&mut t);
            assert!(
                ts.iter().all(|x| !t.obj_now(*x).has_keyword(K::Haste)),
                "until end of turn"
            );
        }),
        ("Titan Forge", || {
            // "{T}, Remove three charge counters from this artifact: Create a 9/9 colorless
            // Golem artifact creature token."
            let mut t = TestGame::new(2);
            let s = with_counters(&mut t, P0, "Titan Forge", "charge", 2);
            assert!(refused(&mut t, P0, s, "9/9", &[]), "two charge counters");
            add_counters(&mut t, s, "charge", 2);
            run(&mut t, P0, s, "9/9", &[]);
            has_counters(&t, s, &[("charge", 1)]);
            made1(
                &t,
                P0,
                &art_creature("Golem Token", (9, 9), &["Golem"], &[]),
            );
        }),
        ("Zombie Infestation", || {
            // "Discard two cards: Create a 2/2 black Zombie creature token."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Zombie Infestation");
            t.hand(P0, "Shock");
            assert!(refused(&mut t, P0, s, "zombie", &[]), "one card");
            t.hand(P0, "Opt");
            run(&mut t, P0, s, "zombie", &[]);
            hands(&t, &[0, 0]);
            yards(&t, &[2, 0]);
            made1(
                &t,
                P0,
                &creature("Zombie Token", (2, 2), &[Black], &["Zombie"], &[]),
            );
        }),
        ("Ghoulcaller Gisa", || {
            // "{B}, {T}, Sacrifice another creature: Create X 2/2 black Zombie creature
            // tokens, where X is the sacrificed creature's power."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Ghoulcaller Gisa");
            pay(&mut t, P0, "B");
            let art = t.battlefield(P0, "Bonesplitter");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            // Elvish Ranger: power 4 (Gisa's is 3; the Ranger's mana value is 3).
            let c = t.battlefield(P0, "Elvish Ranger");
            choose(&mut t, P0, &[c]);
            run(&mut t, P0, s, "zombie", &[]);
            chose_among(&t, c, &[c], &[s, art, theirs]);
            made(
                &t,
                P0,
                4,
                &creature("Zombie Token", (2, 2), &[Black], &["Zombie"], &[]),
            );
        }),
        ("Sigarda, Heron's Grace", || {
            // "{2}, Exile a card from your graveyard: Create a 1/1 white Human Soldier
            // creature token."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Sigarda, Heron's Grace");
            pay(&mut t, P0, "2");
            let theirs = t.graveyard(P1, "Shock");
            assert!(
                refused(&mut t, P0, s, "human soldier", &[]),
                "no card in your graveyard"
            );
            let c = t.graveyard(P0, "Shock");
            choose(&mut t, P0, &[c]);
            run(&mut t, P0, s, "human soldier", &[]);
            chose_among(&t, c, &[c], &[theirs]);
            assert!(now_in(&t, c, Zone::Exile));
            let tok = made1(
                &t,
                P0,
                &creature(
                    "Human Soldier Token",
                    (1, 1),
                    &[White],
                    &["Human", "Soldier"],
                    &[],
                ),
            );
            assert!(
                t.obj_now(tok).has_keyword(K::Hexproof),
                "a Human: hexproof from Sigarda"
            );
        }),
        ("Chivalric Alliance", || {
            // "{2}, Discard a card: Create a 2/2 white and blue Knight creature token with
            // vigilance."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Chivalric Alliance");
            pay(&mut t, P0, "2");
            assert!(refused(&mut t, P0, s, "knight", &[]), "no card to discard");
            t.hand(P0, "Shock");
            run(&mut t, P0, s, "knight", &[]);
            hands(&t, &[0, 0]);
            made1(
                &t,
                P0,
                &creature(
                    "Knight Token",
                    (2, 2),
                    &[White, Blue],
                    &["Knight"],
                    &[K::Vigilance],
                ),
            );
        }),
        ("Baku Altar", || {
            // "{2}, {T}, Remove a ki counter from this artifact: Create a 1/1 colorless
            // Spirit creature token."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Baku Altar");
            pay(&mut t, P0, "2");
            assert!(refused(&mut t, P0, s, "spirit", &[]), "no ki counter");
            add_counters(&mut t, s, "ki", 2);
            run(&mut t, P0, s, "spirit", &[]);
            has_counters(&t, s, &[("ki", 1)]);
            made1(
                &t,
                P0,
                &creature("Spirit Token", (1, 1), &[], &["Spirit"], &[]),
            );
        }),
        ("Bucknard's Everfull Purse", || {
            // "{1}, {T}: Roll a d4 and create a number of Treasure tokens equal to the
            // result. The player to your right gains control of this artifact."
            let mut t = TestGame::new(3);
            let s = t.battlefield(P0, "Bucknard's Everfull Purse");
            pay(&mut t, P0, "1");
            run(&mut t, P0, s, "roll a d4", &[]);
            let rolls: Vec<(u32, u32)> =
                t.g.turn_events
                    .iter()
                    .filter_map(|e| match e {
                        Event::DieRolled {
                            player,
                            sides,
                            result,
                            ..
                        } if *player == P0 => Some((*sides, *result)),
                        _ => None,
                    })
                    .collect();
            assert_eq!(rolls.len(), 1);
            assert_eq!(rolls[0].0, 4, "a d4");
            made(&t, P0, rolls[0].1 as usize, &TREASURE);
            // Players sit in turn order, each next one to the left: P0's right is P2.
            assert_eq!(t.obj_now(s).controller, PlayerId(2));
        }),
        ("Spike Breeder", || {
            // "{2}, Remove a +1/+1 counter from this creature: Create a 1/1 green Spike
            // creature token."
            let mut t = TestGame::new(2);
            let s = with_counters(&mut t, P0, "Spike Breeder", "+1/+1", 3);
            pay(&mut t, P0, "2");
            run(&mut t, P0, s, "spike creature token", &[]);
            has_counters(&t, s, &[("+1/+1", 2)]);
            made1(
                &t,
                P0,
                &creature("Spike Token", (1, 1), &[Green], &["Spike"], &[]),
            );
        }),
        ("Architect of the Untamed", || {
            // "Pay eight {E}: Create a 6/6 colorless Beast artifact creature token."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Architect of the Untamed");
            set_energy(&mut t, P0, 7);
            assert!(refused(&mut t, P0, s, "beast", &[]), "seven energy");
            set_energy(&mut t, P0, 9);
            run(&mut t, P0, s, "beast", &[]);
            assert_eq!(energy(&t, P0), 1);
            made1(
                &t,
                P0,
                &art_creature("Beast Token", (6, 6), &["Beast"], &[]),
            );
        }),
        ("Treasure Vault", || {
            // "{X}{X}, {T}, Sacrifice this land: Create X Treasure tokens."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Treasure Vault");
            pay(&mut t, P0, "4");
            x_is(&mut t, P0, 2);
            run(&mut t, P0, s, "x treasure", &[]);
            assert_eq!(untapped_lands(&t, P0), 0, "{{X}}{{X}} = 4 paid");
            assert!(!t.on_battlefield(s));
            let ts = made(&t, P0, 2, &TREASURE);
            treasure_works(&mut t, P0, ts[0]);
        }),
        ("Security Detail", || {
            // "{W}{W}: Create a 1/1 white Soldier creature token. Activate only if you
            // control no creatures and only once each turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Security Detail");
            pay(&mut t, P0, "WWWW");
            t.battlefield(P1, "Grizzly Bears");
            let c = t.battlefield(P0, "Grizzly Bears");
            assert!(
                refused(&mut t, P0, s, "soldier", &[]),
                "you control a creature"
            );
            t.g.destroy(c, None);
            t.resolve_all();
            run(&mut t, P0, s, "soldier", &[]);
            made1(
                &t,
                P0,
                &creature("Soldier Token", (1, 1), &[White], &["Soldier"], &[]),
            );
            let tok = toks(&t, P0)[0];
            t.g.destroy(tok, None);
            t.resolve_all();
            assert!(refused(&mut t, P0, s, "soldier", &[]), "once each turn");
        }),
        ("Expendable Lackey", || {
            // "{1}{U}, Exile this card from your graveyard: Create a 1/1 blue Fish creature
            // token with "This token can't be blocked." Activate only as a sorcery."
            let mut t = TestGame::new(2);
            let s = t.graveyard(P0, "Expendable Lackey");
            pay(&mut t, P0, "1U");
            p1_turn(&mut t);
            assert!(refused(&mut t, P0, s, "fish", &[]), "only as a sorcery");
            p0_main(&mut t);
            run(&mut t, P0, s, "fish", &[]);
            assert!(now_in(&t, s, Zone::Exile));
            let tok = made1(
                &t,
                P0,
                &creature("Fish Token", (1, 1), &[Blue], &["Fish"], &[]),
            );
            let b = t.battlefield(P1, "Grizzly Bears");
            p0_next_main(&mut t);
            attacking(&mut t, &[tok]);
            assert!(!can_block(&mut t, b, tok), "can't be blocked");
        }),
        ("Ajani, Adversary of Tyrants", || {
            // "−7: You get an emblem with "At the beginning of your end step, create three
            // 1/1 white Cat creature tokens with lifelink.""
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Ajani, Adversary of Tyrants");
            assert!(refused(&mut t, P0, s, "emblem", &[]), "four loyalty");
            add_counters(&mut t, s, "loyalty", 3);
            run(&mut t, P0, s, "emblem", &[]);
            let cat = creature("Cat Token", (1, 1), &[White], &["Cat"], &[K::Lifelink]);
            go_to(&mut t, Step::End);
            t.resolve_all();
            made(&t, P0, 3, &cat);
            t.advance_to(P1, Step::End);
            t.resolve_all();
            made(&t, P0, 3, &cat);
        }),
    ];
    run_rows(rows);
}

/// Regression (compiler, `r705_706_dice.rs`): a clause that rolls a die and uses "the
/// result" in the same sentence set X before the roll, so the amount was 0 (or a previous
/// roll's): Bucknard's Everfull Purse created no Treasure, Jumbo Imp's upkeep and end step
/// triggers put on and removed no counters. X is now set right after the roll (CR 706.4).
#[test]
fn vg2c_the_result_is_read_after_the_roll() {
    cr!("706.4");
    // "At the beginning of your upkeep, roll a six-sided die and put a number of +1/+1
    // counters on this creature equal to the result."
    let mut t = TestGame::new(2);
    let s = t.battlefield(P0, "Jumbo Imp");
    add_counters(&mut t, s, "+1/+1", 1);
    // From the opponent's end step (Jumbo Imp's end step trigger is for yours).
    t.set_step(P1, Step::End);
    upkeep_of(&mut t, P0);
    t.resolve_all();
    let rolls: Vec<u32> =
        t.g.turn_events
            .iter()
            .filter_map(|e| match e {
                Event::DieRolled { result, .. } => Some(*result),
                _ => None,
            })
            .collect();
    assert_eq!(rolls.len(), 1);
    assert!((1..=6).contains(&rolls[0]));
    has_counters(&t, s, &[("+1/+1", 1 + rolls[0])]);
    // "At the beginning of your end step, roll a six-sided die and remove a number of
    // +1/+1 counters from this creature equal to the result."
    add_counters(&mut t, s, "+1/+1", 6);
    go_to(&mut t, Step::End);
    t.resolve_all();
    let rolls: Vec<u32> =
        t.g.turn_events
            .iter()
            .filter_map(|e| match e {
                Event::DieRolled { result, .. } => Some(*result),
                _ => None,
            })
            .collect();
    assert_eq!(rolls.len(), 2);
    has_counters(&t, s, &[("+1/+1", 7 + rolls[0] - rolls[1])]);
}
