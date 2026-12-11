//! verified-gap-2 (chunk C): more activated abilities that create tokens (predefined
//! tokens, tokens counted by counters or cards, tokens with granted abilities). Each row
//! checks every token's full characteristics the text gives, that predefined tokens' and
//! granted abilities work, and a decoy for each target restriction, cost filter and
//! activation restriction.

use super::vg2c_common::*;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

use Color::{Black, Blue, Green, Red, White};

/// A predefined noncreature token named `name` with subtype `sub` and card types `types`.
const fn predefined(
    name: &'static str,
    types: &'static [CardType],
    subs: &'static [&'static str],
) -> Tok {
    Tok {
        name,
        pt: None,
        colors: &[],
        types,
        subs,
        kws: &[],
        tapped: false,
    }
}

#[test]
fn vg2c_tokens_3() {
    cr!("602.2", "111.1", "111.4", "111.10a");
    let rows: &[Row] = &[
        ("Treasure Dredger", || {
            // "{1}, {T}, Pay 1 life: Create a Treasure token."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Treasure Dredger");
            pay(&mut t, P0, "1");
            run(&mut t, P0, s, "treasure", &[]);
            lives(&t, &[19, 20]);
            let tok = made1(&t, P0, &TREASURE);
            treasure_works(&mut t, P0, tok);
        }),
        ("Arnim Zola, Bio-Fanatic", || {
            // "{3}, {T}: Create a tapped 2/1 black Villain creature token with menace.
            // Activate only if there are two or more creature cards in your graveyard."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Arnim Zola, Bio-Fanatic");
            pay(&mut t, P0, "3");
            t.graveyard(P0, "Grizzly Bears");
            t.graveyard(P0, "Shock");
            t.graveyard(P1, "Grizzly Bears");
            assert!(
                refused(&mut t, P0, s, "villain", &[]),
                "one creature card in your graveyard"
            );
            t.graveyard(P0, "Hill Giant");
            run(&mut t, P0, s, "villain", &[]);
            made1(
                &t,
                P0,
                &creature(
                    "Villain Token",
                    (2, 1),
                    &[Black],
                    &["Villain"],
                    &[K::Menace],
                )
                .tapped(),
            );
        }),
        ("Baru, Wurmspeaker", || {
            // "{7}{G}, {T}: Create a 4/4 green Wurm creature token. This ability costs {X}
            // less to activate, where X is the greatest power among Wurms you control."
            // (And "Wurms you control get +2/+2 and have trample.")
            ruling!(
                "Baru, Wurmspeaker",
                "can’t reduce the cost to activate it to less than {G}"
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Baru, Wurmspeaker");
            let w = t.battlefield(P0, "Scaled Wurm");
            t.battlefield(P1, "Scaled Wurm");
            assert_eq!(t.pt(w), (9, 8));
            assert!(
                refused(&mut t, P0, s, "wurm creature token", &[]),
                "{{G}} at least"
            );
            pay(&mut t, P0, "G");
            run(&mut t, P0, s, "wurm creature token", &[]);
            let tok = toks(&t, P0)[0];
            is_tok(
                &t,
                P0,
                tok,
                &creature("Wurm Token", (6, 6), &[Green], &["Wurm"], &[K::Trample]),
            );
            let base = &t.obj_now(tok).base;
            assert_eq!(
                (base.power, base.toughness),
                (Some(4), Some(4)),
                "a 4/4 Wurm"
            );
            assert!(!base.has_keyword(K::Trample), "trample from Baru");
            // A smaller Wurm reduces less.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Baru, Wurmspeaker");
            t.battlefield(P0, "Broodhunter Wurm");
            // An opponent's bigger Wurm doesn't count.
            t.battlefield(P1, "Scaled Wurm");
            pay(&mut t, P0, "G");
            assert!(
                refused(&mut t, P0, s, "wurm creature token", &[]),
                "{{1}}{{G}} with a 6/5 Wurm"
            );
            pay(&mut t, P0, "1");
            run(&mut t, P0, s, "wurm creature token", &[]);
            assert_eq!(toks(&t, P0).len(), 1);
        }),
        ("Vraska, Relic Seeker", || {
            // "+2: Create a 2/2 black Pirate creature token with menace."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Vraska, Relic Seeker");
            run(&mut t, P0, s, "pirate", &[]);
            made1(
                &t,
                P0,
                &creature("Pirate Token", (2, 2), &[Black], &["Pirate"], &[K::Menace]),
            );
            assert_eq!(t.counters(s, "loyalty"), 8);
        }),
        ("Varina, Lich Queen", || {
            // "{2}, Exile two cards from your graveyard: Create a tapped 2/2 black Zombie
            // creature token."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Varina, Lich Queen");
            pay(&mut t, P0, "2");
            let a = t.graveyard(P0, "Shock");
            let theirs = t.graveyard(P1, "Opt");
            assert!(
                refused(&mut t, P0, s, "tapped 2/2", &[]),
                "one card in your graveyard"
            );
            let b = t.graveyard(P0, "Opt");
            choose(&mut t, P0, &[a, b]);
            run(&mut t, P0, s, "tapped 2/2", &[]);
            chose_among(&t, a, &[a, b], &[theirs]);
            all_in(&t, &[a, b], Zone::Exile);
            made1(
                &t,
                P0,
                &creature("Zombie Token", (2, 2), &[Black], &["Zombie"], &[]).tapped(),
            );
        }),
        ("Myojin of Blooming Dawn", || {
            // "Remove an indestructible counter from Myojin of Blooming Dawn: Create a 1/1
            // colorless Spirit creature token for each permanent you control."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Myojin of Blooming Dawn");
            t.lands(P0, "Plains", 2);
            t.lands(P1, "Plains", 5);
            assert!(
                refused(&mut t, P0, s, "for each permanent", &[]),
                "no indestructible counter"
            );
            add_counters(&mut t, s, "indestructible", 1);
            run(&mut t, P0, s, "for each permanent", &[]);
            no_counters(&t, &[s]);
            made(
                &t,
                P0,
                3,
                &creature("Spirit Token", (1, 1), &[], &["Spirit"], &[]),
            );
        }),
        ("Sanctifier of Souls", || {
            // "{2}{W}, Exile a creature card from your graveyard: Create a 1/1 white Spirit
            // creature token with flying." (And "Whenever another creature you control
            // enters, this creature gets +1/+1 until end of turn.")
            ruling!(
                "Sanctifier of Souls",
                "You can’t activate it while Sanctifier of Souls is in your graveyard."
            );
            let mut t = TestGame::new(2);
            pay(&mut t, P0, "2W");
            let c = t.graveyard(P0, "Grizzly Bears");
            let in_yard = t.graveyard(P0, "Sanctifier of Souls");
            choose(&mut t, P0, &[c]);
            assert!(
                refused(&mut t, P0, in_yard, "spirit", &[]),
                "not from the graveyard"
            );
            let s = t.battlefield(P0, "Sanctifier of Souls");
            let shock = t.graveyard(P0, "Shock");
            let theirs = t.graveyard(P1, "Grizzly Bears");
            choose(&mut t, P0, &[c]);
            run(&mut t, P0, s, "spirit", &[]);
            chose_among(&t, c, &[c, in_yard], &[shock, theirs]);
            assert!(now_in(&t, c, Zone::Exile));
            made1(
                &t,
                P0,
                &creature("Spirit Token", (1, 1), &[White], &["Spirit"], &[K::Flying]),
            );
            assert_eq!(t.pt(s), (3, 4), "the token entered");
        }),
        ("Ethereal Absolution", || {
            // "{2}{W}{B}: Exile target card from an opponent's graveyard. If it was a
            // creature card, you create a 1/1 white and black Spirit creature token with
            // flying." (Its static gives creatures you control +1/+1.)
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Ethereal Absolution");
            pay(&mut t, P0, "2WB2WB");
            let c = t.graveyard(P1, "Grizzly Bears");
            let shock = t.graveyard(P1, "Shock");
            let mine = t.graveyard(P0, "Grizzly Bears");
            run(&mut t, P0, s, "opponent's graveyard", &[ob(shock)]);
            offers(&t, P0, &[c, shock], &[mine]);
            assert!(now_in(&t, shock, Zone::Exile));
            assert!(toks(&t, P0).is_empty(), "not a creature card: no token");
            run(&mut t, P0, s, "opponent's graveyard", &[ob(c)]);
            let tok = made1(
                &t,
                P0,
                &creature(
                    "Spirit Token",
                    (2, 2),
                    &[White, Black],
                    &["Spirit"],
                    &[K::Flying],
                ),
            );
            let base = &t.obj_now(tok).base;
            assert_eq!(
                (base.power, base.toughness),
                (Some(1), Some(1)),
                "a 1/1 token"
            );
        }),
        ("Budoka Gardener // Dokai, Weaver of Life", || {
            // Dokai: "{4}{G}{G}, {T}: Create an X/X green Elemental creature token, where X
            // is the number of lands you control."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Budoka Gardener");
            assert!(mtg_engine::flip::flip(&mut t.g, s));
            t.g.recompute();
            pay(&mut t, P0, "4GG");
            t.lands(P0, "Forest", 1);
            t.lands(P1, "Forest", 3);
            run(&mut t, P0, s, "x/x green elemental", &[]);
            made1(
                &t,
                P0,
                &creature("Elemental Token", (7, 7), &[Green], &["Elemental"], &[]),
            );
        }),
        ("Melded Moxite", || {
            // "{3}, Sacrifice this artifact: Create a tapped 2/2 colorless Robot artifact
            // creature token."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Melded Moxite");
            pay(&mut t, P0, "3");
            run(&mut t, P0, s, "robot", &[]);
            assert!(!t.on_battlefield(s));
            made1(
                &t,
                P0,
                &art_creature("Robot Token", (2, 2), &["Robot"], &[]).tapped(),
            );
        }),
        ("Niko Aris", || {
            // "−1: Create a Shard token."
            ruling!("Niko Aris", "A Shard token is a colorless enchantment with “{2}, Sacrifice this enchantment: Scry 1, then draw a card.”");
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Niko Aris");
            run(&mut t, P0, s, "shard token", &[]);
            assert_eq!(t.counters(s, "loyalty"), 2);
            let tok = made1(
                &t,
                P0,
                &predefined("Shard Token", &[CardType::Enchantment], &["Shard"]),
            );
            pay(&mut t, P0, "2");
            run(&mut t, P0, tok, "scry 1", &[]);
            assert_eq!(super::structure_seed_common::scries(&t), vec![1]);
            hands(&t, &[1, 0]);
            assert!(!t.on_battlefield(tok));
        }),
        ("Reckoner Bankbuster", || {
            // "{2}, {T}, Remove a charge counter from this Vehicle: Draw a card. Then if
            // there are no charge counters on this Vehicle, create a Treasure token and a
            // 1/1 colorless Pilot creature token with "This token crews Vehicles as though
            // its power were 2 greater.""
            let mut t = TestGame::new(2);
            let s = with_counters(&mut t, P0, "Reckoner Bankbuster", "charge", 2);
            let gob = t.battlefield(P0, "Raging Goblin");
            assert!(
                !crew_with(&mut t, P0, s, &[gob]),
                "a 1/1 alone doesn't crew 3"
            );
            pay(&mut t, P0, "2");
            run(&mut t, P0, s, "draw a card", &[]);
            hands(&t, &[1, 0]);
            assert!(toks(&t, P0).is_empty(), "a charge counter left: no tokens");
            p0_next_main(&mut t);
            run(&mut t, P0, s, "draw a card", &[]);
            no_counters(&t, &[s]);
            let ts = toks(&t, P0);
            assert_eq!(ts.len(), 2);
            let (tr, pilot) = if t.obj_now(ts[0]).chars.is_creature() {
                (ts[1], ts[0])
            } else {
                (ts[0], ts[1])
            };
            is_tok(&t, P0, tr, &TREASURE);
            is_tok(
                &t,
                P0,
                pilot,
                &creature("Pilot Token", (1, 1), &[], &["Pilot"], &[]),
            );
            assert!(t.obj_now(pilot).chars.abilities.iter().any(|a| a
                .text
                .contains("crews Vehicles as though its power were 2 greater")));
            assert!(
                refused(&mut t, P0, s, "draw a card", &[]),
                "no charge counter"
            );
            // The 1/1 Pilot crews as though its power were 3: alone, it crews 3.
            assert!(crew_with(&mut t, P0, s, &[pilot]), "the Pilot crews 3");
            assert!(is_tapped(&t, pilot) && !is_tapped(&t, gob));
            assert!(t.obj_now(s).chars.is_creature());
        }),
        ("Cradle of the Accursed", || {
            // "{3}, {T}, Sacrifice this land: Create a 2/2 black Zombie creature token.
            // Activate only as a sorcery."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Cradle of the Accursed");
            pay(&mut t, P0, "3");
            p1_turn(&mut t);
            assert!(refused(&mut t, P0, s, "zombie", &[]), "only as a sorcery");
            p0_main(&mut t);
            run(&mut t, P0, s, "zombie", &[]);
            assert!(!t.on_battlefield(s));
            made1(
                &t,
                P0,
                &creature("Zombie Token", (2, 2), &[Black], &["Zombie"], &[]),
            );
        }),
        ("Hall of Tagsin", || {
            // "{4}, {T}: Create a tapped Powerstone token."
            ruling!(
                "Hall of Tagsin",
                "Powerstone tokens are a kind of predefined token."
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Hall of Tagsin");
            pay(&mut t, P0, "4");
            run(&mut t, P0, s, "powerstone", &[]);
            let tok = made1(
                &t,
                P0,
                &Tok {
                    tapped: true,
                    ..predefined("Powerstone Token", &[CardType::Artifact], &["Powerstone"])
                },
            );
            p0_next_main(&mut t);
            act(&mut t, P0, tok, "add {c}", &[]).expect("its mana ability");
            assert_eq!(pool_str(&t, P0), "C");
        }),
        ("Goro-Goro, Disciple of Ryusei", || {
            // "{3}{R}{R}: Create a 5/5 red Dragon Spirit creature token with flying.
            // Activate only if you control an attacking modified creature."
            ruling!("Goro-Goro, Disciple of Ryusei", "A creature with a counter on it is considered modified no matter what kind of counter it is");
            ruling!("Goro-Goro, Disciple of Ryusei", "An Aura controlled by an opponent does not cause a creature you control to be modified.");
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Goro-Goro, Disciple of Ryusei");
            pay(&mut t, P0, "3RR");
            let a = t.battlefield(P0, "Grizzly Bears");
            let idle = with_counters(&mut t, P0, "Hill Giant", "charge", 1);
            let aura = t.battlefield(P1, "Holy Strength");
            let b = t.battlefield(P0, "Craw Wurm");
            attach(&mut t, aura, b);
            attacking(&mut t, &[a, b]);
            assert!(
                refused(&mut t, P0, s, "dragon spirit", &[]),
                "no attacking modified creature"
            );
            add_counters(&mut t, a, "charge", 1);
            run(&mut t, P0, s, "dragon spirit", &[]);
            made1(
                &t,
                P0,
                &creature(
                    "Dragon Spirit Token",
                    (5, 5),
                    &[Red],
                    &["Dragon", "Spirit"],
                    &[K::Flying],
                ),
            );
            let _ = idle;
        }),
        ("Vilespawn Spider", || {
            // "{2}{G}{U}, {T}, Sacrifice this creature: Create a 1/1 green Insect creature
            // token for each creature card in your graveyard. Activate only as a sorcery."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Vilespawn Spider");
            pay(&mut t, P0, "2GU");
            t.graveyard(P0, "Grizzly Bears");
            t.graveyard(P0, "Hill Giant");
            t.graveyard(P0, "Shock");
            t.graveyard(P1, "Grizzly Bears");
            p1_turn(&mut t);
            assert!(refused(&mut t, P0, s, "insect", &[]), "only as a sorcery");
            p0_main(&mut t);
            run(&mut t, P0, s, "insect", &[]);
            made(
                &t,
                P0,
                3,
                &creature("Insect Token", (1, 1), &[Green], &["Insect"], &[]),
            );
        }),
        ("The Unbeatable Squirrel Girl", || {
            // "I LOVE Squirrels! — {1}{G}{G}{G}: Create X 1/1 green Squirrel creature
            // tokens, where X is the number of Squirrels you control."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "The Unbeatable Squirrel Girl");
            pay(&mut t, P0, "1GGG");
            t.battlefield(P0, "Squirrelanoids");
            t.battlefield(P1, "Squirrelanoids");
            t.battlefield(P0, "Grizzly Bears");
            run(&mut t, P0, s, "x 1/1", &[]);
            made(
                &t,
                P0,
                2,
                &creature("Squirrel Token", (1, 1), &[Green], &["Squirrel"], &[]),
            );
        }),
        ("Pride of the Clouds", || {
            // "Forecast — {2}{W}{U}, Reveal this creature from your hand: Create a 1/1 white
            // and blue Bird creature token with flying. (Activate only during your upkeep
            // and only once each turn.)"
            let mut t = TestGame::new(2);
            let s = t.hand(P0, "Pride of the Clouds");
            pay(&mut t, P0, "2WU2WU");
            assert!(refused(&mut t, P0, s, "bird", &[]), "not in your upkeep");
            upkeep_of(&mut t, P1);
            assert!(refused(&mut t, P0, s, "bird", &[]), "an opponent's upkeep");
            upkeep_of(&mut t, P0);
            run(&mut t, P0, s, "bird", &[]);
            assert!(now_in(&t, s, Zone::Hand(P0)), "revealed, it stays in hand");
            assert!(revealed(&t, "Pride of the Clouds"));
            made1(
                &t,
                P0,
                &creature(
                    "Bird Token",
                    (1, 1),
                    &[White, Blue],
                    &["Bird"],
                    &[K::Flying],
                ),
            );
            assert!(refused(&mut t, P0, s, "bird", &[]), "once each turn");
        }),
        ("Realm of Koh", || {
            // "{3}{B}, {T}: Create a 1/1 colorless Spirit creature token with "This token
            // can't block or be blocked by non-Spirit creatures.""
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Realm of Koh");
            pay(&mut t, P0, "3B");
            run(&mut t, P0, s, "spirit", &[]);
            let tok = made1(
                &t,
                P0,
                &creature("Spirit Token", (1, 1), &[], &["Spirit"], &[]),
            );
            let bear = t.battlefield(P1, "Grizzly Bears");
            let spirit = t.battlefield(P1, "Vampire Revenant");
            p0_next_main(&mut t);
            attacking(&mut t, &[tok]);
            assert!(!can_block(&mut t, bear, tok), "not by non-Spirits");
            assert!(can_block(&mut t, spirit, tok), "a Spirit can");
            // It can't block non-Spirits either.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Realm of Koh");
            pay(&mut t, P0, "3B");
            run(&mut t, P0, s, "spirit", &[]);
            let tok = toks(&t, P0)[0];
            let bear = t.battlefield(P1, "Grizzly Bears");
            let spirit = t.battlefield(P1, "Waxmane Baku");
            t.set_step(P1, Step::PrecombatMain);
            super::structure_seed_common::declare(&mut t, &[(bear, pl(P0)), (spirit, pl(P0))]);
            t.advance_to(P1, Step::DeclareAttackers);
            assert!(!can_block(&mut t, tok, bear));
            assert!(can_block(&mut t, tok, spirit));
        }),
        ("Midsummer Revel", || {
            // "{G}, Sacrifice this enchantment: Create X 3/3 green Beast creature tokens,
            // where X is the number of verse counters on this enchantment."
            let mut t = TestGame::new(2);
            let s = with_counters(&mut t, P0, "Midsummer Revel", "verse", 2);
            pay(&mut t, P0, "G");
            run(&mut t, P0, s, "beast", &[]);
            assert!(!t.on_battlefield(s));
            made(
                &t,
                P0,
                2,
                &creature("Beast Token", (3, 3), &[Green], &["Beast"], &[]),
            );
        }),
        ("Spider-Slayer, Hatred Honed", || {
            // "{6}, Exile this card from your graveyard: Create two tapped 1/1 colorless
            // Robot artifact creature tokens with flying."
            let mut t = TestGame::new(2);
            let s = t.graveyard(P0, "Spider-Slayer, Hatred Honed");
            pay(&mut t, P0, "6");
            run(&mut t, P0, s, "robot", &[]);
            assert!(now_in(&t, s, Zone::Exile));
            made(
                &t,
                P0,
                2,
                &art_creature("Robot Token", (1, 1), &["Robot"], &[K::Flying]).tapped(),
            );
        }),
        ("Saheeli, the Gifted", || {
            // "+1: Create a 1/1 colorless Servo artifact creature token."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Saheeli, the Gifted");
            run(&mut t, P0, s, "servo", &[]);
            made1(
                &t,
                P0,
                &art_creature("Servo Token", (1, 1), &["Servo"], &[]),
            );
            assert_eq!(t.counters(s, "loyalty"), 5);
        }),
    ];
    run_rows(rows);
}
