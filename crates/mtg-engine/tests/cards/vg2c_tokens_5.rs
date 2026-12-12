//! verified-gap-2 (chunk C): activated abilities that create tokens, last part. Each row
//! checks every token's full characteristics the text gives, that predefined tokens' and
//! granted abilities work, and a decoy for each target restriction, cost filter and
//! activation restriction.

use super::structure_seed_common::go_to;
use super::vg2c_common::*;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

use Color::{Black, Blue, Green, White};

#[test]
fn vg2c_tokens_6() {
    cr!("602.2", "111.1", "111.4", "111.10a");
    let rows: &[Row] = &[
        ("The Ooze", || {
            // "{T}: Exile target card from a graveyard. Create a Mutagen token."
            ruling!("The Ooze", "Mutagen tokens are a kind of predefined token.");
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "The Ooze");
            let c = t.graveyard(P1, "Shock");
            let hand = t.hand(P1, "Opt");
            run(&mut t, P0, s, "mutagen", &[ob(c)]);
            offers(&t, P0, &[c], &[hand]);
            assert!(now_in(&t, c, Zone::Exile));
            let tok = made1(
                &t,
                P0,
                &Tok {
                    name: "Mutagen Token",
                    subs: &["Mutagen"],
                    ..TREASURE
                },
            );
            let b = t.battlefield(P1, "Grizzly Bears");
            pay(&mut t, P0, "1");
            run(&mut t, P0, tok, "+1/+1 counter", &[ob(b)]);
            has_counters(&t, b, &[("+1/+1", 1)]);
            assert!(!t.on_battlefield(tok));
        }),
        ("Vessel of Ephemera", || {
            // "{2}{W}, Sacrifice this enchantment: Create two 1/1 white Spirit creature
            // tokens with flying."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Vessel of Ephemera");
            pay(&mut t, P0, "2W");
            run(&mut t, P0, s, "spirit", &[]);
            assert!(!t.on_battlefield(s));
            made(
                &t,
                P0,
                2,
                &creature("Spirit Token", (1, 1), &[White], &["Spirit"], &[K::Flying]),
            );
        }),
        ("Shrine of Loyal Legions", || {
            // "{3}, {T}, Sacrifice this artifact: Create a 1/1 colorless Phyrexian Myr
            // artifact creature token for each charge counter on this artifact."
            let mut t = TestGame::new(2);
            let s = with_counters(&mut t, P0, "Shrine of Loyal Legions", "charge", 3);
            add_counters(&mut t, s, "+1/+1", 2);
            pay(&mut t, P0, "3");
            run(&mut t, P0, s, "phyrexian myr", &[]);
            made(
                &t,
                P0,
                3,
                &art_creature("Phyrexian Myr Token", (1, 1), &["Phyrexian", "Myr"], &[]),
            );
        }),
        ("Halo Scarab", || {
            // "{2}, Exile this card from your graveyard: Create a Treasure token."
            let mut t = TestGame::new(2);
            let s = t.graveyard(P0, "Halo Scarab");
            pay(&mut t, P0, "2");
            run(&mut t, P0, s, "treasure", &[]);
            assert!(now_in(&t, s, Zone::Exile));
            let tok = made1(&t, P0, &TREASURE);
            treasure_works(&mut t, P0, tok);
        }),
        ("The Great Mound", || {
            // "{3}, {T}: Create a tapped Vibranium token. (It's an artifact with
            // indestructible and "{T}: Add {C}. This mana can't be spent to cast a
            // nonartifact spell.")"
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "The Great Mound");
            pay(&mut t, P0, "3");
            run(&mut t, P0, s, "vibranium", &[]);
            let tok = made1(
                &t,
                P0,
                &Tok {
                    name: "Vibranium Token",
                    subs: &["Vibranium"],
                    tapped: true,
                    ..TREASURE
                },
            );
            assert!(t.obj_now(tok).has_keyword(K::Indestructible));
            p0_next_main(&mut t);
            act(&mut t, P0, tok, "add {c}", &[]).expect("its mana ability");
            assert_eq!(pool_str(&t, P0), "C");
        }),
        ("Hoofprints of the Stag", || {
            // "{2}{W}, Remove four hoofprint counters from this enchantment: Create a 4/4
            // white Elemental creature token with flying. Activate only during your turn."
            let mut t = TestGame::new(2);
            let s = with_counters(&mut t, P0, "Hoofprints of the Stag", "hoofprint", 3);
            pay(&mut t, P0, "2W");
            assert!(refused(&mut t, P0, s, "elemental", &[]), "three counters");
            add_counters(&mut t, s, "hoofprint", 2);
            p1_turn(&mut t);
            assert!(
                refused(&mut t, P0, s, "elemental", &[]),
                "only during your turn"
            );
            p0_main(&mut t);
            run(&mut t, P0, s, "elemental", &[]);
            has_counters(&t, s, &[("hoofprint", 1)]);
            made1(
                &t,
                P0,
                &creature(
                    "Elemental Token",
                    (4, 4),
                    &[White],
                    &["Elemental"],
                    &[K::Flying],
                ),
            );
        }),
        ("Voldaren Estate", || {
            // "{5}, {T}: Create a Blood token. This ability costs {1} less to activate for
            // each Vampire you control."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Voldaren Estate");
            t.battlefield(P0, "Highborn Vampire");
            t.battlefield(P0, "Gifted Aetherborn");
            t.battlefield(P1, "Highborn Vampire");
            pay(&mut t, P0, "2");
            assert!(refused(&mut t, P0, s, "blood", &[]), "{{3}}");
            pay(&mut t, P0, "1");
            run(&mut t, P0, s, "blood", &[]);
            assert_eq!(untapped_lands(&t, P0), 0);
            made1(
                &t,
                P0,
                &Tok {
                    name: "Blood Token",
                    subs: &["Blood"],
                    ..TREASURE
                },
            );
        }),
        ("Big Apple, 3 a.m.", || {
            // "{5}, {T}: Create a 1/1 black Rat creature token for each opponent you have."
            let mut t = TestGame::new(3);
            let s = t.battlefield(P0, "Big Apple, 3 a.m.");
            pay(&mut t, P0, "5");
            run(&mut t, P0, s, "rat", &[]);
            made(
                &t,
                P0,
                2,
                &creature("Rat Token", (1, 1), &[Black], &["Rat"], &[]),
            );
        }),
        ("Legion's Landing // Adanto, the First Fort", || {
            // Adanto: "{2}{W}, {T}: Create a 1/1 white Vampire creature token with
            // lifelink."
            let mut t = TestGame::new(2);
            let s = back_face(&mut t, P0, "Legion's Landing");
            pay(&mut t, P0, "2W");
            run(&mut t, P0, s, "vampire", &[]);
            made1(
                &t,
                P0,
                &creature(
                    "Vampire Token",
                    (1, 1),
                    &[White],
                    &["Vampire"],
                    &[K::Lifelink],
                ),
            );
            assert!(is_tapped(&t, s));
        }),
        ("Tamiyo, Compleated Sage", || {
            // "−X: Exile target nonland permanent card with mana value X from your
            // graveyard. Create a token that's a copy of that card."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Tamiyo, Compleated Sage");
            let c = t.graveyard(P0, "Grizzly Bears");
            let three = t.graveyard(P0, "Centaur Courser");
            let land = t.graveyard(P0, "Forest");
            let spell = t.graveyard(P0, "Mind Rot");
            let cs = t.graveyard(P0, "Counterspell");
            let theirs = t.graveyard(P1, "Grizzly Bears");
            x_is(&mut t, P0, 2);
            run(&mut t, P0, s, "-x:", &[ob(c)]);
            offers(&t, P0, &[c], &[three, land, spell, cs, theirs]);
            assert!(now_in(&t, c, Zone::Exile));
            assert_eq!(t.counters(s, "loyalty"), 3);
            made1(
                &t,
                P0,
                &Tok {
                    name: "Grizzly Bears",
                    ..creature("", (2, 2), &[Green], &["Bear"], &[])
                },
            );
            // X = 0: a nonland permanent card, not a land card (also mana value 0).
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Tamiyo, Compleated Sage");
            let orn = t.graveyard(P0, "Ornithopter");
            let land = t.graveyard(P0, "Forest");
            x_is(&mut t, P0, 0);
            run(&mut t, P0, s, "-x:", &[ob(orn)]);
            offers(&t, P0, &[orn], &[land]);
            assert_eq!(t.counters(s, "loyalty"), 5);
            made1(
                &t,
                P0,
                &Tok {
                    name: "Ornithopter",
                    ..art_creature("", (0, 2), &["Thopter"], &[K::Flying])
                },
            );
        }),
        ("Prosperous Partnership", || {
            // "Tap three untapped creatures you control: Create a Treasure token."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Prosperous Partnership");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let tapped = t.battlefield(P0, "Craw Wurm");
            t.g.tap(tapped);
            let art = t.battlefield(P0, "Bonesplitter");
            let mut cs: Vec<ObjectId> =
                (0..2).map(|_| t.battlefield(P0, "Grizzly Bears")).collect();
            assert!(
                refused(&mut t, P0, s, "treasure", &[]),
                "two untapped creatures"
            );
            cs.push(t.battlefield_sick(P0, "Hill Giant"));
            choose(&mut t, P0, &cs);
            run(&mut t, P0, s, "treasure", &[]);
            chose_among(&t, cs[0], &cs, &[theirs, tapped, art]);
            assert!(all_tapped(&t, &cs));
            let tok = made1(&t, P0, &TREASURE);
            treasure_works(&mut t, P0, tok);
        }),
        ("Ayula's Influence", || {
            // "Discard a land card: Create a 2/2 green Bear creature token."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Ayula's Influence");
            let shock = t.hand(P0, "Shock");
            assert!(refused(&mut t, P0, s, "bear", &[]), "no land card");
            let land = t.hand(P0, "Forest");
            choose(&mut t, P0, &[land]);
            run(&mut t, P0, s, "bear", &[]);
            chose_among(&t, land, &[land], &[shock]);
            assert!(now_in(&t, land, Zone::Graveyard(P0)));
            made1(
                &t,
                P0,
                &creature("Bear Token", (2, 2), &[Green], &["Bear"], &[]),
            );
        }),
        ("Memorial to Glory", || {
            // "{3}{W}, {T}, Sacrifice this land: Create two 1/1 white Soldier creature
            // tokens."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Memorial to Glory");
            pay(&mut t, P0, "3W");
            run(&mut t, P0, s, "soldier", &[]);
            assert!(!t.on_battlefield(s));
            made(
                &t,
                P0,
                2,
                &creature("Soldier Token", (1, 1), &[White], &["Soldier"], &[]),
            );
        }),
        ("Great Arashin City", || {
            // "{1}{B}, {T}, Exile a creature card from your graveyard: Create a 1/1 white
            // Spirit creature token."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Great Arashin City");
            pay(&mut t, P0, "1B");
            let shock = t.graveyard(P0, "Shock");
            let theirs = t.graveyard(P1, "Grizzly Bears");
            assert!(
                refused(&mut t, P0, s, "spirit", &[]),
                "no creature card in your graveyard"
            );
            let c = t.graveyard(P0, "Grizzly Bears");
            choose(&mut t, P0, &[c]);
            run(&mut t, P0, s, "spirit", &[]);
            chose_among(&t, c, &[c], &[shock, theirs]);
            assert!(now_in(&t, c, Zone::Exile));
            made1(
                &t,
                P0,
                &creature("Spirit Token", (1, 1), &[White], &["Spirit"], &[]),
            );
        }),
        ("Horn of Gondor", || {
            // "{3}, {T}: Create X 1/1 white Human Soldier creature tokens, where X is the
            // number of Humans you control."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Horn of Gondor");
            pay(&mut t, P0, "3");
            t.battlefield(P0, "Valeron Outlander");
            t.battlefield(P0, "Vernadi Shieldmate");
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Valeron Outlander");
            run(&mut t, P0, s, "human soldier", &[]);
            made(
                &t,
                P0,
                2,
                &creature(
                    "Human Soldier Token",
                    (1, 1),
                    &[White],
                    &["Human", "Soldier"],
                    &[],
                ),
            );
        }),
        ("Undercity Scrounger", || {
            // "{T}: Create a Treasure token. Activate only if a creature died this turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Undercity Scrounger");
            let art = t.battlefield(P0, "Bonesplitter");
            t.g.destroy(art, None);
            t.resolve_all();
            assert!(
                refused(&mut t, P0, s, "treasure", &[]),
                "only an artifact died"
            );
            let c = t.battlefield(P1, "Grizzly Bears");
            t.g.destroy(c, None);
            t.resolve_all();
            run(&mut t, P0, s, "treasure", &[]);
            let tok = made1(&t, P0, &TREASURE);
            treasure_works(&mut t, P0, tok);
        }),
        ("Teyo, the Shieldmage", || {
            // "−2: Create a 0/3 white Wall creature token with defender."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Teyo, the Shieldmage");
            run(&mut t, P0, s, "wall", &[]);
            made1(
                &t,
                P0,
                &creature("Wall Token", (0, 3), &[White], &["Wall"], &[K::Defender]),
            );
            assert_eq!(t.counters(s, "loyalty"), 3);
        }),
        ("Cogworker's Puzzleknot", || {
            // "{1}{W}, Sacrifice this artifact: Create a 1/1 colorless Servo artifact
            // creature token."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Cogworker's Puzzleknot");
            pay(&mut t, P0, "1W");
            run(&mut t, P0, s, "servo", &[]);
            assert!(!t.on_battlefield(s));
            made1(
                &t,
                P0,
                &art_creature("Servo Token", (1, 1), &["Servo"], &[]),
            );
        }),
        ("Whirler Virtuoso", || {
            // "Pay {E}{E}{E}: Create a 1/1 colorless Thopter artifact creature token with
            // flying."
            ruling!(
                "Whirler Virtuoso",
                "You can't pay more energy counters than you have."
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Whirler Virtuoso");
            set_energy(&mut t, P0, 2);
            set_energy(&mut t, P1, 5);
            assert!(refused(&mut t, P0, s, "thopter", &[]), "two energy");
            set_energy(&mut t, P0, 6);
            run(&mut t, P0, s, "thopter", &[]);
            run(&mut t, P0, s, "thopter", &[]);
            assert_eq!((energy(&t, P0), energy(&t, P1)), (0, 5));
            made(
                &t,
                P0,
                2,
                &art_creature("Thopter Token", (1, 1), &["Thopter"], &[K::Flying]),
            );
        }),
        ("Eternal Student", || {
            // "{1}{B}, Exile this card from your graveyard: Create two 1/1 white and black
            // Inkling creature tokens with flying."
            let mut t = TestGame::new(2);
            let s = t.graveyard(P0, "Eternal Student");
            pay(&mut t, P0, "1B");
            run(&mut t, P0, s, "inkling", &[]);
            assert!(now_in(&t, s, Zone::Exile));
            made(
                &t,
                P0,
                2,
                &creature(
                    "Inkling Token",
                    (1, 1),
                    &[White, Black],
                    &["Inkling"],
                    &[K::Flying],
                ),
            );
        }),
        ("Graf Harvest", || {
            // "{3}{B}, Exile a creature card from your graveyard: Create a 2/2 black Zombie
            // creature token." (And "Zombies you control have menace.")
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Graf Harvest");
            pay(&mut t, P0, "3B");
            let shock = t.graveyard(P0, "Shock");
            let theirs = t.graveyard(P1, "Grizzly Bears");
            let c = t.graveyard(P0, "Grizzly Bears");
            choose(&mut t, P0, &[c]);
            run(&mut t, P0, s, "zombie", &[]);
            chose_among(&t, c, &[c], &[shock, theirs]);
            let tok = made1(
                &t,
                P0,
                &creature("Zombie Token", (2, 2), &[Black], &["Zombie"], &[K::Menace]),
            );
            assert!(
                !t.obj_now(tok).base.has_keyword(K::Menace),
                "menace from Graf Harvest"
            );
        }),
        ("Drana's Chosen", || {
            // "Cohort — {T}, Tap an untapped Ally you control: Create a tapped 2/2 black
            // Zombie creature token."
            ruling!(
                "Drana's Chosen",
                "However, the other Ally you tap can be one that just came under your control."
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Drana's Chosen");
            let c = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Kyoshi Warrior Guard");
            assert!(refused(&mut t, P0, s, "zombie", &[]), "no other Ally");
            let ally = t.battlefield_sick(P0, "Kyoshi Warrior Guard");
            choose(&mut t, P0, &[ally]);
            run(&mut t, P0, s, "zombie", &[]);
            chose_among(&t, ally, &[ally], &[s, c, theirs]);
            made1(
                &t,
                P0,
                &creature("Zombie Token", (2, 2), &[Black], &["Zombie"], &[]).tapped(),
            );
        }),
        ("Stoic Grove-Guide", || {
            // "{1}{B/G}, Exile this card from your graveyard: Create a 2/2 black and green
            // Elf creature token. Activate only as a sorcery."
            let mut t = TestGame::new(2);
            let s = t.graveyard(P0, "Stoic Grove-Guide");
            pay(&mut t, P0, "1G");
            p1_turn(&mut t);
            assert!(
                refused(&mut t, P0, s, "elf creature", &[]),
                "only as a sorcery"
            );
            p0_main(&mut t);
            run(&mut t, P0, s, "elf creature", &[]);
            assert!(now_in(&t, s, Zone::Exile));
            made1(
                &t,
                P0,
                &creature("Elf Token", (2, 2), &[Black, Green], &["Elf"], &[]),
            );
        }),
        ("Shorikai, Genesis Engine", || {
            // "{1}, {T}: Draw two cards, then discard a card. Create a 1/1 colorless Pilot
            // creature token with "This token crews Vehicles as though its power were 2
            // greater.""
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Shorikai, Genesis Engine");
            let bank = t.battlefield(P0, "Reckoner Bankbuster");
            let gob = t.battlefield(P0, "Raging Goblin");
            assert!(
                !crew_with(&mut t, P0, bank, &[gob]),
                "a 1/1 alone doesn't crew 3"
            );
            pay(&mut t, P0, "1");
            let c = t.hand(P0, "Shock");
            choose(&mut t, P0, &[c]);
            run(&mut t, P0, s, "pilot", &[]);
            assert!(now_in(&t, c, Zone::Graveyard(P0)));
            hands(&t, &[2, 0]);
            let tok = made1(
                &t,
                P0,
                &creature("Pilot Token", (1, 1), &[], &["Pilot"], &[]),
            );
            assert!(t.obj_now(tok).chars.abilities.iter().any(|a| a
                .text
                .contains("crews Vehicles as though its power were 2 greater")));
            // The 1/1 Pilot crews as though its power were 3: alone, it crews 3.
            assert!(crew_with(&mut t, P0, bank, &[tok]), "the Pilot crews 3");
            assert!(is_tapped(&t, tok) && !is_tapped(&t, gob));
            assert!(t.obj_now(bank).chars.is_creature());
        }),
        ("Quest for the Gravelord", || {
            // "Remove three quest counters from this enchantment and sacrifice it: Create a
            // 5/5 black Zombie Giant creature token."
            let mut t = TestGame::new(2);
            let s = with_counters(&mut t, P0, "Quest for the Gravelord", "quest", 2);
            assert!(
                refused(&mut t, P0, s, "zombie giant", &[]),
                "two quest counters"
            );
            add_counters(&mut t, s, "quest", 1);
            run(&mut t, P0, s, "zombie giant", &[]);
            assert!(!t.on_battlefield(s));
            made1(
                &t,
                P0,
                &creature(
                    "Zombie Giant Token",
                    (5, 5),
                    &[Black],
                    &["Zombie", "Giant"],
                    &[],
                ),
            );
        }),
        ("Saproling Cluster", || {
            // "{1}, Discard a card: Create a 1/1 green Saproling creature token. Any player
            // may activate this ability."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Saproling Cluster");
            let mine = t.lands(P0, "Forest", 1);
            let theirs = t.lands(P1, "Forest", 1);
            let c = t.hand(P1, "Shock");
            let my_card = t.hand(P0, "Opt");
            run(&mut t, P1, s, "saproling", &[]);
            assert!(all_tapped(&t, &theirs) && !all_tapped(&t, &mine), "P1 pays");
            assert!(now_in(&t, c, Zone::Graveyard(P1)) && now_in(&t, my_card, Zone::Hand(P0)));
            made1(
                &t,
                P1,
                &creature("Saproling Token", (1, 1), &[Green], &["Saproling"], &[]),
            );
        }),
        ("Redrock Sentinel", || {
            // "{2}, {T}, Sacrifice a land: Draw a card and create a Treasure token."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Redrock Sentinel");
            pay(&mut t, P0, "2");
            let art = t.battlefield(P0, "Bonesplitter");
            let theirs = t.battlefield(P1, "Forest");
            let land = t.battlefield(P0, "Forest");
            choose(&mut t, P0, &[land]);
            run(&mut t, P0, s, "treasure", &[]);
            chose_among(&t, land, &[land], &[art, theirs, s]);
            assert!(!t.on_battlefield(land));
            hands(&t, &[1, 0]);
            let tok = made1(&t, P0, &TREASURE);
            treasure_works(&mut t, P0, tok);
        }),
    ];
    run_rows(rows);
}
