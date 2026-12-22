//! verified-gap-2 (chunk C): activated abilities that create tokens, continued: tokens
//! with delayed sacrifice or exile, predefined tokens (Blood, Food, Junk, Treasure),
//! tokens counted by graveyard contents, and tokens with granted abilities. Each row checks
//! every token's full characteristics the text gives, that its abilities work, and a decoy
//! for each target restriction, cost filter and activation restriction.

use super::structure_seed_common::{go_to, surveils};
use super::vg2c_common::*;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

use Color::{Black, Green, Red, White};

#[test]
fn vg2c_tokens_4() {
    cr!("602.2", "111.1", "111.4", "701.21a");
    let rows: &[Row] = &[
        ("Instrument of the Bards", || {
            // "{3}{G}, {T}: Search your library for a creature card with mana value equal
            // to the number of harmony counters on Instrument of the Bards, reveal it, and
            // put it into your hand. If that card is legendary, create a Treasure token.
            // Then shuffle."
            for (pick, legendary) in [(1usize, true), (0, false)] {
                let mut t = TestGame::new(2);
                let s = with_counters(&mut t, P0, "Instrument of the Bards", "harmony", 2);
                pay(&mut t, P0, "3G");
                let lib = stack(
                    &mut t,
                    P0,
                    &[
                        "Grizzly Bears",
                        "Ant-Man, Scott Lang",
                        "Hill Giant",
                        "Shock",
                        "Counterspell",
                    ],
                );
                choose(&mut t, P0, &[lib[pick]]);
                run(&mut t, P0, s, "search your library", &[]);
                last_offers(&t, &lib[..2], &lib[2..]);
                assert!(now_in(&t, lib[pick], Zone::Hand(P0)));
                assert!(revealed(&t, t.obj_now(lib[pick]).chars.name.as_str()));
                assert!(shuffled(&t, P0));
                if legendary {
                    let tok = made1(&t, P0, &TREASURE);
                    treasure_works(&mut t, P0, tok);
                } else {
                    assert!(toks(&t, P0).is_empty(), "not legendary: no Treasure");
                }
            }
        }),
        ("Heron-Blessed Geist", || {
            // "{3}{W}, Exile this card from your graveyard: Create two 1/1 white Spirit
            // creature tokens with flying. Activate only if you control an enchantment and
            // only as a sorcery."
            let mut t = TestGame::new(2);
            let s = t.graveyard(P0, "Heron-Blessed Geist");
            pay(&mut t, P0, "3W");
            t.battlefield(P1, "Simic Ascendancy");
            t.battlefield(P0, "Bonesplitter");
            assert!(
                refused(&mut t, P0, s, "two 1/1", &[]),
                "no enchantment of yours"
            );
            t.battlefield(P0, "Hoarder's Overflow");
            p1_turn(&mut t);
            assert!(refused(&mut t, P0, s, "two 1/1", &[]), "only as a sorcery");
            p0_main(&mut t);
            run(&mut t, P0, s, "two 1/1", &[]);
            assert!(now_in(&t, s, Zone::Exile));
            made(
                &t,
                P0,
                2,
                &creature("Spirit Token", (1, 1), &[White], &["Spirit"], &[K::Flying]),
            );
        }),
        ("Pet Avengers", || {
            // "Power-up — {6}{G}: Put a +1/+1 counter on this creature and create a 3/2
            // white Hero creature token with vigilance."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Pet Avengers");
            old(&mut t, s);
            pay(&mut t, P0, "6G");
            run(&mut t, P0, s, "power-up", &[]);
            has_counters(&t, s, &[("+1/+1", 1)]);
            made1(
                &t,
                P0,
                &creature("Hero Token", (3, 2), &[White], &["Hero"], &[K::Vigilance]),
            );
            pay(&mut t, P0, "6G");
            assert!(refused(&mut t, P0, s, "power-up", &[]), "only once");
        }),
        ("Mask of the Jadecrafter", || {
            // "{X}, {T}, Sacrifice this artifact: Create an X/X colorless Golem artifact
            // creature token. Activate only as a sorcery."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Mask of the Jadecrafter");
            pay(&mut t, P0, "3");
            p1_turn(&mut t);
            x_is(&mut t, P0, 3);
            assert!(refused(&mut t, P0, s, "x/x", &[]), "only as a sorcery");
            p0_main(&mut t);
            x_is(&mut t, P0, 3);
            run(&mut t, P0, s, "x/x", &[]);
            assert_eq!(untapped_lands(&t, P0), 0, "X = 3 paid");
            made1(
                &t,
                P0,
                &art_creature("Golem Token", (3, 3), &["Golem"], &[]),
            );
        }),
        ("Rakka Mar", || {
            // "{R}, {T}: Create a 3/1 red Elemental creature token with haste."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Rakka Mar");
            pay(&mut t, P0, "R");
            run(&mut t, P0, s, "elemental", &[]);
            made1(
                &t,
                P0,
                &creature(
                    "Elemental Token",
                    (3, 1),
                    &[Red],
                    &["Elemental"],
                    &[K::Haste],
                ),
            );
        }),
        ("Chandra, Acolyte of Flame", || {
            // "0: Create two 1/1 red Elemental creature tokens. They gain haste. Sacrifice
            // them at the beginning of the next end step."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Chandra, Acolyte of Flame");
            run(&mut t, P0, s, "create two", &[]);
            let ts = made(
                &t,
                P0,
                2,
                &creature(
                    "Elemental Token",
                    (1, 1),
                    &[Red],
                    &["Elemental"],
                    &[K::Haste],
                ),
            );
            assert_eq!(t.counters(s, "loyalty"), 4);
            go_to(&mut t, Step::End);
            t.resolve_all();
            assert!(
                ts.iter()
                    .all(|x| matches!(left_to(&t, *x), Some(Zone::Graveyard(P0)))),
                "sacrificed at the next end step"
            );
        }),
        ("Chandra, Flamecaller", || {
            // "+1: Create two 3/1 red Elemental creature tokens with haste. Exile them at
            // the beginning of the next end step."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Chandra, Flamecaller");
            run(&mut t, P0, s, "+1:", &[]);
            let ts = made(
                &t,
                P0,
                2,
                &creature(
                    "Elemental Token",
                    (3, 1),
                    &[Red],
                    &["Elemental"],
                    &[K::Haste],
                ),
            );
            assert_eq!(t.counters(s, "loyalty"), 5);
            go_to(&mut t, Step::End);
            t.resolve_all();
            assert!(
                ts.iter()
                    .all(|x| matches!(left_to(&t, *x), Some(Zone::Exile))),
                "exiled at the next end step"
            );
        }),
        ("Sigarda's Imprisonment", || {
            // "{4}{W}: Exile enchanted creature. Create a Blood token."
            ruling!(
                "Sigarda's Imprisonment",
                "Only the controller of Sigarda's Imprisonment may activate its activated ability."
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Sigarda's Imprisonment");
            let c = t.battlefield(P1, "Hill Giant");
            attach(&mut t, s, c);
            pay(&mut t, P1, "4W");
            assert!(refused(&mut t, P1, s, "blood", &[]), "only its controller");
            pay(&mut t, P0, "4W");
            run(&mut t, P0, s, "blood", &[]);
            assert!(now_in(&t, c, Zone::Exile));
            let tok = made1(
                &t,
                P0,
                &Tok {
                    name: "Blood Token",
                    subs: &["Blood"],
                    ..TREASURE
                },
            );
            let card = t.hand(P0, "Shock");
            pay(&mut t, P0, "1");
            choose(&mut t, P0, &[card]);
            run(&mut t, P0, tok, "draw a card", &[]);
            assert!(now_in(&t, card, Zone::Graveyard(P0)));
            hands(&t, &[1, 0]);
            assert!(!t.on_battlefield(tok));
        }),
        ("Broodspinner", || {
            // "{4}{B}{G}, {T}, Sacrifice this creature: Create a number of 1/1 black and
            // green Insect creature tokens with flying equal to the number of card types
            // among cards in your graveyard."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Broodspinner");
            pay(&mut t, P0, "4BG");
            t.graveyard(P0, "Shock");
            t.graveyard(P0, "Bonesplitter");
            t.graveyard(P0, "Opt");
            t.graveyard(P1, "Swords to Plowshares");
            t.graveyard(P1, "Forest");
            run(&mut t, P0, s, "insect", &[]);
            // Instant, artifact and (Broodspinner itself, sacrificed) creature.
            made(
                &t,
                P0,
                3,
                &creature(
                    "Insect Token",
                    (1, 1),
                    &[Black, Green],
                    &["Insect"],
                    &[K::Flying],
                ),
            );
        }),
        ("Heliod, God of the Sun", || {
            // "{2}{W}{W}: Create a 2/1 white Cleric enchantment creature token." (And
            // "Other creatures you control have vigilance.")
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Heliod, God of the Sun");
            pay(&mut t, P0, "2WW");
            run(&mut t, P0, s, "cleric", &[]);
            let tok = made1(
                &t,
                P0,
                &Tok {
                    types: &[CardType::Enchantment, CardType::Creature],
                    ..creature(
                        "Cleric Token",
                        (2, 1),
                        &[White],
                        &["Cleric"],
                        &[K::Vigilance],
                    )
                },
            );
            assert!(
                !t.obj_now(tok).base.has_keyword(K::Vigilance),
                "vigilance from Heliod"
            );
        }),
        ("Hammer of Purphoros", || {
            // "{2}{R}, {T}, Sacrifice a land: Create a 3/3 colorless Golem enchantment
            // artifact creature token." (And "Creatures you control have haste.")
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Hammer of Purphoros");
            pay(&mut t, P0, "2R");
            let art = t.battlefield(P0, "Bonesplitter");
            let theirs = t.battlefield(P1, "Forest");
            let land = t.battlefield(P0, "Forest");
            choose(&mut t, P0, &[land]);
            run(&mut t, P0, s, "golem", &[]);
            chose_among(&t, land, &[land], &[art, theirs]);
            made1(
                &t,
                P0,
                &Tok {
                    types: &[
                        CardType::Enchantment,
                        CardType::Artifact,
                        CardType::Creature,
                    ],
                    ..art_creature("Golem Token", (3, 3), &["Golem"], &[K::Haste])
                },
            );
        }),
        ("Essence Anchor", || {
            // "{T}: Create a 2/2 black Zombie Druid creature token. Activate only during
            // your turn and only if a card left your graveyard this turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Essence Anchor");
            let c = t.graveyard(P0, "Grizzly Bears");
            let theirs = t.graveyard(P1, "Grizzly Bears");
            let gone = t.g.current(theirs);
            t.g.move_object(
                gone,
                Zone::Exile,
                mtg_engine::events::MoveCause::Effect,
                None,
            );
            assert!(
                refused(&mut t, P0, s, "zombie druid", &[]),
                "only a card of the opponent's graveyard left"
            );
            let cur = t.g.current(c);
            t.g.move_object(
                cur,
                Zone::Exile,
                mtg_engine::events::MoveCause::Effect,
                None,
            );
            p1_turn(&mut t);
            assert!(
                refused(&mut t, P0, s, "zombie druid", &[]),
                "only during your turn"
            );
            p0_main(&mut t);
            run(&mut t, P0, s, "zombie druid", &[]);
            made1(
                &t,
                P0,
                &creature(
                    "Zombie Druid Token",
                    (2, 2),
                    &[Black],
                    &["Zombie", "Druid"],
                    &[],
                ),
            );
        }),
        ("Serpent Generator", || {
            // "{4}, {T}: Create a 1/1 colorless Snake artifact creature token. It has
            // "Whenever this creature deals damage to a player, that player gets a poison
            // counter.""
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Serpent Generator");
            pay(&mut t, P0, "4");
            run(&mut t, P0, s, "snake", &[]);
            let tok = made1(
                &t,
                P0,
                &art_creature("Snake Token", (1, 1), &["Snake"], &[]),
            );
            t.g.deal_damage(tok, pl(P1), 1, false);
            t.resolve_all();
            assert_eq!(t.g.player(P1).counters.get("poison").copied(), Some(1));
            assert_eq!(
                t.g.player(P0).counters.get("poison").copied().unwrap_or(0),
                0
            );
        }),
        ("Mines of Moria", || {
            // "{3}{R}, {T}, Exile three cards from your graveyard: Create two Treasure
            // tokens."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Mines of Moria");
            pay(&mut t, P0, "3R");
            let a = t.graveyard(P0, "Shock");
            let b = t.graveyard(P0, "Opt");
            let theirs = t.graveyard(P1, "Opt");
            assert!(
                refused(&mut t, P0, s, "two treasure", &[]),
                "two cards in your graveyard"
            );
            let c = t.graveyard(P0, "Grizzly Bears");
            choose(&mut t, P0, &[a, b, c]);
            run(&mut t, P0, s, "two treasure", &[]);
            chose_among(&t, a, &[a, b, c], &[theirs]);
            all_in(&t, &[a, b, c], Zone::Exile);
            let ts = made(&t, P0, 2, &TREASURE);
            treasure_works(&mut t, P0, ts[0]);
        }),
        ("Dragon Whisperer", || {
            // "Formidable — {4}{R}{R}: Create a 4/4 red Dragon creature token with flying.
            // Activate only if creatures you control have total power 8 or greater."
            ruling!("Dragon Whisperer", "Once you activate these abilities, it doesn't matter what happens to the total power of creatures you control.");
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Dragon Whisperer");
            pay(&mut t, P0, "4RR");
            let g = t.battlefield(P0, "Hill Giant");
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Craw Wurm");
            assert!(
                refused(&mut t, P0, s, "4/4 red dragon", &[]),
                "total power 7"
            );
            t.battlefield(P0, "Raging Goblin");
            act(&mut t, P0, s, "4/4 red dragon", &[]).expect("total power 8");
            t.g.destroy(g, None);
            t.resolve_all();
            made1(
                &t,
                P0,
                &creature("Dragon Token", (4, 4), &[Red], &["Dragon"], &[K::Flying]),
            );
        }),
        ("Zariel, Archduke of Avernus", || {
            // "0: Create a 1/1 red Devil creature token with "When this token dies, it
            // deals 1 damage to any target.""
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Zariel, Archduke of Avernus");
            run(&mut t, P0, s, "devil", &[]);
            let tok = made1(
                &t,
                P0,
                &creature("Devil Token", (1, 1), &[Red], &["Devil"], &[]),
            );
            assert_eq!(t.counters(s, "loyalty"), 4);
            t.answer_targets(P0, &[pl(P1)]);
            t.g.destroy(tok, None);
            t.resolve_all();
            lives(&t, &[20, 19]);
        }),
        ("Hellion Crucible", || {
            // "{1}{R}, {T}, Remove two pressure counters from this land and sacrifice it:
            // Create a 4/4 red Hellion creature token with haste."
            let mut t = TestGame::new(2);
            let s = with_counters(&mut t, P0, "Hellion Crucible", "pressure", 1);
            pay(&mut t, P0, "1R");
            assert!(
                refused(&mut t, P0, s, "hellion", &[]),
                "one pressure counter"
            );
            add_counters(&mut t, s, "pressure", 1);
            run(&mut t, P0, s, "hellion", &[]);
            assert!(!t.on_battlefield(s));
            made1(
                &t,
                P0,
                &creature("Hellion Token", (4, 4), &[Red], &["Hellion"], &[K::Haste]),
            );
        }),
        ("The Underworld Cookbook", || {
            // "{T}, Discard a card: Create a Food token."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "The Underworld Cookbook");
            assert!(refused(&mut t, P0, s, "food", &[]), "no card to discard");
            let c = t.hand(P0, "Shock");
            run(&mut t, P0, s, "food", &[]);
            assert!(now_in(&t, c, Zone::Graveyard(P0)));
            let tok = made1(&t, P0, &FOOD);
            pay(&mut t, P0, "2");
            run(&mut t, P0, tok, "gain 3 life", &[]);
            lives(&t, &[23, 20]);
        }),
        ("Legion Extruder", || {
            // "{2}, {T}, Sacrifice another artifact: Create a 3/3 colorless Golem artifact
            // creature token."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Legion Extruder");
            pay(&mut t, P0, "2");
            let c = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Bonesplitter");
            assert!(refused(&mut t, P0, s, "golem", &[]), "no other artifact");
            let art = t.battlefield(P0, "Bonesplitter");
            choose(&mut t, P0, &[art]);
            run(&mut t, P0, s, "golem", &[]);
            chose_among(&t, art, &[art], &[s, c, theirs]);
            made1(
                &t,
                P0,
                &art_creature("Golem Token", (3, 3), &["Golem"], &[]),
            );
        }),
        ("Thundering Spineback", || {
            // "{5}{G}: Create a 3/3 green Dinosaur creature token with trample." (And
            // "Other Dinosaurs you control get +1/+1.")
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Thundering Spineback");
            pay(&mut t, P0, "5G");
            run(&mut t, P0, s, "dinosaur", &[]);
            let tok = made1(
                &t,
                P0,
                &creature(
                    "Dinosaur Token",
                    (4, 4),
                    &[Green],
                    &["Dinosaur"],
                    &[K::Trample],
                ),
            );
            let base = &t.obj_now(tok).base;
            assert_eq!(
                (base.power, base.toughness),
                (Some(3), Some(3)),
                "a 3/3 token"
            );
        }),
        ("Spawning Bed", || {
            // "{6}, {T}, Sacrifice this land: Create three 1/1 colorless Eldrazi Scion
            // creature tokens. They have "Sacrifice this token: Add {C}.""
            ruling!(
                "Spawning Bed",
                "Eldrazi and Scion are each separate creature types."
            );
            ruling!("Spawning Bed", "Note that Eldrazi Scions are 1/1, not 0/1.");
            ruling!(
                "Spawning Bed",
                "Sacrificing an Eldrazi Scion creature token to add {C} is a mana ability."
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Spawning Bed");
            pay(&mut t, P0, "6");
            run(&mut t, P0, s, "eldrazi scion", &[]);
            let ts = made(
                &t,
                P0,
                3,
                &creature(
                    "Eldrazi Scion Token",
                    (1, 1),
                    &[],
                    &["Eldrazi", "Scion"],
                    &[],
                ),
            );
            let a = t
                .obj_now(ts[0])
                .chars
                .abilities
                .iter()
                .find(|a| a.text.to_lowercase().contains("add {c}"))
                .cloned()
                .expect("its ability");
            assert!(
                matches!(&a.kind, mtg_engine::ability::AbilityKind::Activated(x) if x.is_mana_ability)
            );
            act(&mut t, P0, ts[0], "add {c}", &[]).expect("its mana ability");
            assert_eq!(pool_str(&t, P0), "C");
            assert_eq!(t.stack_len(), 0, "no stack");
        }),
        ("Leering Onlooker", || {
            // "{2}{B}{B}, Exile this card from your graveyard: Create two tapped 1/1 black
            // Bat creature tokens with flying."
            let mut t = TestGame::new(2);
            let s = t.graveyard(P0, "Leering Onlooker");
            pay(&mut t, P0, "2BB");
            run(&mut t, P0, s, "bat", &[]);
            assert!(now_in(&t, s, Zone::Exile));
            made(
                &t,
                P0,
                2,
                &creature("Bat Token", (1, 1), &[Black], &["Bat"], &[K::Flying]).tapped(),
            );
        }),
        ("Junktown", || {
            // "{4}{R}, {T}, Sacrifice this land: Create three Junk tokens."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Junktown");
            pay(&mut t, P0, "4R");
            run(&mut t, P0, s, "junk", &[]);
            assert!(!t.on_battlefield(s));
            let ts = made(
                &t,
                P0,
                3,
                &Tok {
                    name: "Junk Token",
                    subs: &["Junk"],
                    ..TREASURE
                },
            );
            let top = t.library_top(P0, "Shock");
            run(&mut t, P0, ts[0], "exile the top card", &[]);
            assert!(now_in(&t, top, Zone::Exile));
            assert!(!t.on_battlefield(ts[0]));
        }),
    ];
    run_rows(rows);
}
