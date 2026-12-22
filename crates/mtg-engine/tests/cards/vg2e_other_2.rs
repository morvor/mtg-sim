//! verified-gap-2 (chunk E): activated abilities that change a permanent's color, land type
//! or creature type, remove a keyword, switch power and toughness, or set base power and
//! toughness. Each row checks the exact new characteristics (CR 613.1e-f, 613.4b, 613.4d,
//! 305.7: a land that becomes a basic land type loses its old land types and mana abilities),
//! that "until end of turn" effects end and others don't, the decoys of each target
//! restriction, each cost and activation restriction, and "any player may activate".

use super::vg2e_common::*;
use mtg_engine::testing::*;
use mtg_engine::types::CardType as T;
use mtg_engine::*;

/// Whether the land `id`'s abilities now include "{T}: Add {M}." for the mana symbol `m`
/// (lowercase, like "{b}").
fn makes(t: &TestGame, id: ObjectId, m: &str) -> bool {
    ability_texts(t, id)
        .iter()
        .any(|a| a.contains("add") && a.contains(m))
}

#[test]
fn vg2e_becomes_a_color() {
    cr!("602.2", "613.1e", "105.3", "115.1c", "514.2");
    let rows: &[Row] = &[
        ("Metathran Transport", || {
            // "{U}: Target creature becomes blue until end of turn." (Fylamarid: the same
            // structure.) The green Bears become blue only (not green and blue); a
            // noncreature isn't offered.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Metathran Transport");
            pay(&mut t, P0, "U");
            let b = t.battlefield(P1, "Grizzly Bears");
            let stone = t.battlefield(P1, "Mind Stone");
            act(&mut t, P0, s, "becomes blue", &[ob(b)]).unwrap();
            offers(&t, P0, &[b, s], &[stone]);
            t.resolve_all();
            assert_eq!(colors_of(&t, b), vec![Color::Blue]);
            next_turn(&mut t);
            assert_eq!(colors_of(&t, b), vec![Color::Green], "until end of turn");
        }),
        ("Ersatz Gnomes", || {
            // "{T}: Target permanent becomes colorless until end of turn." A card in a
            // graveyard isn't a permanent.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Ersatz Gnomes");
            let b = t.battlefield(P1, "Grizzly Bears");
            let anthem = t.battlefield(P1, "Glorious Anthem");
            let card = t.graveyard(P1, "Hill Giant");
            act(&mut t, P0, s, "target permanent", &[ob(b)]).unwrap();
            offers(&t, P0, &[b, anthem, s], &[card]);
            t.resolve_all();
            assert!(colors_of(&t, b).is_empty(), "colorless");
            assert_eq!(colors_of(&t, anthem), vec![Color::White], "only the target");
            next_turn(&mut t);
            assert_eq!(colors_of(&t, b), vec![Color::Green], "until end of turn");
        }),
        ("Tam, Mindful First-Year", || {
            // "{T}: Target creature you control becomes all colors until end of turn." P1's
            // creature and P0's noncreature aren't offered.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Tam, Mindful First-Year");
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let stone = t.battlefield(P0, "Mind Stone");
            act(&mut t, P0, s, "all colors", &[ob(b)]).unwrap();
            offers(&t, P0, &[b, s], &[theirs, stone]);
            t.resolve_all();
            assert_eq!(colors_of(&t, b).len(), 5, "all five colors");
            next_turn(&mut t);
            assert_eq!(colors_of(&t, b), vec![Color::Green], "until end of turn");
        }),
        ("Tidal Visionary", || {
            // "{T}: Target creature becomes the color of your choice until end of turn."
            // Black chosen.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Tidal Visionary");
            let b = t.battlefield(P1, "Grizzly Bears");
            let stone = t.battlefield(P1, "Mind Stone");
            pick_color(&mut t, P0, Color::Black);
            act(&mut t, P0, s, "color of your choice", &[ob(b)]).unwrap();
            offers(&t, P0, &[b, s], &[stone]);
            t.resolve_all();
            assert_eq!(colors_of(&t, b), vec![Color::Black]);
            next_turn(&mut t);
            assert_eq!(colors_of(&t, b), vec![Color::Green], "until end of turn");
        }),
        ("Alchor's Tomb", || {
            // "{2}, {T}: Target permanent you control becomes the color of your choice. (This
            // effect lasts indefinitely.)" Red chosen; P1's permanent isn't offered; still
            // red on later turns.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Alchor's Tomb");
            pay(&mut t, P0, "2");
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            pick_color(&mut t, P0, Color::Red);
            act(&mut t, P0, s, "color of your choice", &[ob(b)]).unwrap();
            offers(&t, P0, &[b, s], &[theirs]);
            t.resolve_all();
            assert_eq!(colors_of(&t, b), vec![Color::Red]);
            p0_next_main(&mut t);
            assert_eq!(colors_of(&t, b), vec![Color::Red], "indefinitely");
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2e_land_becomes_a_type() {
    cr!("602.2", "305.7", "613.1d", "115.1c", "514.2");
    let rows: &[Row] = &[
        ("Slimy Kavu", || {
            // "{T}: Target land becomes a Swamp until end of turn." A Forest becomes a Swamp
            // (it taps for {B}, not {G}); a nonland isn't offered.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Slimy Kavu");
            let f = t.battlefield(P1, "Forest");
            let b = t.battlefield(P1, "Grizzly Bears");
            act(&mut t, P0, s, "becomes a swamp", &[ob(f)]).unwrap();
            offers(&t, P0, &[f], &[b, s]);
            t.resolve_all();
            assert_eq!(subtypes_of(&t, f), vec!["Swamp"]);
            assert!(
                makes(&t, f, "{b}") && !makes(&t, f, "{g}"),
                "taps for {{B}}"
            );
            next_turn(&mut t);
            assert_eq!(subtypes_of(&t, f), vec!["Forest"], "until end of turn");
        }),
        ("Kavu Recluse", || {
            // "{T}: Target land becomes a Forest until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Kavu Recluse");
            let l = t.battlefield(P1, "Island");
            let b = t.battlefield(P1, "Grizzly Bears");
            act(&mut t, P0, s, "becomes a forest", &[ob(l)]).unwrap();
            offers(&t, P0, &[l], &[b, s]);
            t.resolve_all();
            assert_eq!(subtypes_of(&t, l), vec!["Forest"]);
            assert!(
                makes(&t, l, "{g}") && !makes(&t, l, "{u}"),
                "taps for {{G}}"
            );
            next_turn(&mut t);
            assert_eq!(subtypes_of(&t, l), vec!["Island"], "until end of turn");
        }),
        ("Thelonite Monk", || {
            // "{T}, Sacrifice a green creature: Target land becomes a Forest. (This effect
            // lasts indefinitely.)" A snow Island stays snow. A creature that isn't green
            // and P1's green creature can't be sacrificed; the Monk itself can.
            ruling!(
                "Thelonite Monk",
                "Will not add or remove the supertype snow"
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Thelonite Monk");
            let fodder = t.battlefield(P0, "Grizzly Bears");
            let red = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let l = t.battlefield(P1, "Snow-Covered Island");
            let stone = t.battlefield(P1, "Mind Stone");
            choose(&mut t, P0, &[fodder]);
            act(&mut t, P0, s, "becomes a forest", &[ob(l)]).unwrap();
            offers(&t, P0, &[l], &[stone]);
            t.resolve_all();
            chose_among_moved(&t, fodder, &[fodder, s], &[red, theirs]);
            assert_eq!(subtypes_of(&t, l), vec!["Forest"]);
            assert!(
                t.obj_now(l)
                    .chars
                    .supertypes
                    .contains(mtg_engine::types::Supertype::Snow),
                "still snow"
            );
            p0_next_main(&mut t);
            assert_eq!(subtypes_of(&t, l), vec!["Forest"], "indefinitely");
        }),
        ("Dreamwinder", || {
            // "{U}, Sacrifice an Island: Target land becomes an Island until end of turn." A
            // Plains and P1's Island can't be sacrificed.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Dreamwinder");
            pay(&mut t, P0, "U");
            let isl = t.battlefield(P0, "Island");
            let plains = t.battlefield(P0, "Plains");
            let theirs = t.battlefield(P1, "Island");
            let l = t.battlefield(P1, "Mountain");
            let b = t.battlefield(P1, "Grizzly Bears");
            choose(&mut t, P0, &[isl]);
            act(&mut t, P0, s, "becomes an island", &[ob(l)]).unwrap();
            offers(&t, P0, &[l, plains, theirs], &[b, s]);
            t.resolve_all();
            chose_among_moved(&t, isl, &[isl], &[plains, theirs]);
            assert_eq!(subtypes_of(&t, l), vec!["Island"]);
            assert!(makes(&t, l, "{u}") && !makes(&t, l, "{r}"));
            next_turn(&mut t);
            assert_eq!(subtypes_of(&t, l), vec!["Mountain"], "until end of turn");
        }),
        ("Kukemssa Serpent", || {
            // "{U}, Sacrifice an Island: Target land an opponent controls becomes an Island
            // until end of turn." P0's land isn't offered; a Plains and P1's Island can't be
            // sacrificed.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Kukemssa Serpent");
            pay(&mut t, P0, "U");
            let isl = t.battlefield(P0, "Island");
            t.battlefield(P0, "Island");
            let mine = t.battlefield(P0, "Plains");
            let l = t.battlefield(P1, "Mountain");
            choose(&mut t, P0, &[isl]);
            let theirs = t.battlefield(P1, "Island");
            act(&mut t, P0, s, "becomes an island", &[ob(l)]).unwrap();
            offers(&t, P0, &[l], &[mine, isl]);
            t.resolve_all();
            assert!(!t.on_battlefield(isl), "sacrificed");
            chose_among_moved(&t, isl, &[isl], &[mine, theirs]);
            assert_eq!(subtypes_of(&t, l), vec!["Island"]);
            next_turn(&mut t);
            assert_eq!(subtypes_of(&t, l), vec!["Mountain"], "until end of turn");
        }),
        ("Tideshaper Mystic", || {
            // "{T}: Target land becomes the basic land type of your choice until end of turn.
            // Activate only during your turn." Refused on P1's turn.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Tideshaper Mystic");
            let l = t.battlefield(P1, "Forest");
            let b = t.battlefield(P1, "Grizzly Bears");
            t.set_step(P1, Step::PrecombatMain);
            assert!(
                refused(&mut t, P0, s, "basic land type", &[ob(l)]),
                "P1's turn"
            );
            t.set_step(P0, Step::PrecombatMain);
            pick_land_type(&mut t, P0, "Mountain");
            act(&mut t, P0, s, "basic land type", &[ob(l)]).unwrap();
            offers(&t, P0, &[l], &[b, s]);
            t.resolve_all();
            assert_eq!(subtypes_of(&t, l), vec!["Mountain"]);
            assert!(makes(&t, l, "{r}") && !makes(&t, l, "{g}"));
            next_turn(&mut t);
            assert_eq!(subtypes_of(&t, l), vec!["Forest"], "until end of turn");
        }),
        ("Mystic Compass", || {
            // "{1}, {T}: Target land becomes the basic land type of your choice until end of
            // turn." Plains chosen.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Mystic Compass");
            pay(&mut t, P0, "1");
            let l = t.battlefield(P1, "Swamp");
            let b = t.battlefield(P1, "Grizzly Bears");
            pick_land_type(&mut t, P0, "Plains");
            act(&mut t, P0, s, "basic land type", &[ob(l)]).unwrap();
            offers(&t, P0, &[l], &[b, s]);
            t.resolve_all();
            assert_eq!(subtypes_of(&t, l), vec!["Plains"]);
            assert!(makes(&t, l, "{w}") && !makes(&t, l, "{b}"));
            next_turn(&mut t);
            assert_eq!(subtypes_of(&t, l), vec!["Swamp"], "until end of turn");
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2e_becomes_a_creature_type() {
    cr!("602.2", "613.1d", "205.1a", "514.2");
    let rows: &[Row] = &[
        ("Mistform Wakecaster", || {
            // "{2}{U}{U}, {T}: Choose a creature type. Each creature you control becomes that
            // type until end of turn." Each of P0's creatures becomes a Goblin only; P1's
            // don't.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Mistform Wakecaster");
            pay(&mut t, P0, "2UU");
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            pick_ctype(&mut t, P0, "Goblin");
            run(&mut t, P0, s, "each creature you control", &[]);
            assert_eq!(subtypes_of(&t, b), vec!["Goblin"]);
            assert_eq!(subtypes_of(&t, s), vec!["Goblin"]);
            assert_eq!(subtypes_of(&t, theirs), vec!["Bear"], "only P0's");
            next_turn(&mut t);
            assert_eq!(subtypes_of(&t, b), vec!["Bear"], "until end of turn");
        }),
        ("Mistform Mask", || {
            // "{1}: Enchanted creature becomes the creature type of your choice until end of
            // turn." Only the enchanted creature.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Mistform Mask");
            pay(&mut t, P0, "1");
            let b = t.battlefield(P1, "Grizzly Bears");
            let other = t.battlefield(P1, "Grizzly Bears");
            attach(&mut t, s, b);
            pick_ctype(&mut t, P0, "Elf");
            run(&mut t, P0, s, "creature type of your choice", &[]);
            assert_eq!(subtypes_of(&t, b), vec!["Elf"]);
            assert_eq!(
                subtypes_of(&t, other),
                vec!["Bear"],
                "only the enchanted one"
            );
            next_turn(&mut t);
            assert_eq!(subtypes_of(&t, b), vec!["Bear"], "until end of turn");
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2e_loses_a_keyword() {
    cr!("602.2", "613.1f", "514.2");
    let rows: &[Row] = &[
        ("Grozoth", || {
            // "{4}: This creature loses defender until end of turn." It can attack.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Grozoth");
            pay(&mut t, P0, "4");
            run(&mut t, P0, s, "loses defender", &[]);
            assert!(!t.obj_now(s).has_keyword(K::Defender));
            attacking(&mut t, &[s]);
            assert!(t.g.is_attacking(s), "it attacks");
            next_turn(&mut t);
            assert!(t.obj_now(s).has_keyword(K::Defender), "until end of turn");
        }),
        ("Torpid Moloch", || {
            // "Sacrifice three lands: This creature loses defender until end of turn." Two
            // lands and a nonland, or P1's lands: refused.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Torpid Moloch");
            let lands = t.lands(P0, "Mountain", 2);
            let stone = t.battlefield(P0, "Mind Stone");
            t.lands(P1, "Mountain", 3);
            assert!(
                refused(&mut t, P0, s, "sacrifice three lands", &[]),
                "two lands"
            );
            let third = t.battlefield(P0, "Forest");
            let mut all = lands.clone();
            all.push(third);
            choose(&mut t, P0, &all);
            run(&mut t, P0, s, "sacrifice three lands", &[]);
            chose_among_moved(&t, all[0], &all, &[stone, s]);
            for l in &all {
                assert!(!t.on_battlefield(*l), "sacrificed");
            }
            assert!(t.on_battlefield(stone));
            assert!(!t.obj_now(s).has_keyword(K::Defender));
            next_turn(&mut t);
            assert!(t.obj_now(s).has_keyword(K::Defender), "until end of turn");
        }),
        ("Vintara Elephant", || {
            // "{3}: This creature loses trample until end of turn. Any player may activate
            // this ability." P1 activates it.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Vintara Elephant");
            let l = pay(&mut t, P1, "3");
            run(&mut t, P1, s, "loses trample", &[]);
            assert!(all_tapped(&t, &l), "P1 paid");
            assert!(!t.obj_now(s).has_keyword(K::Trample));
            next_turn(&mut t);
            assert!(t.obj_now(s).has_keyword(K::Trample), "until end of turn");
        }),
        ("Ribbon Snake", || {
            // "{2}: This creature loses flying until end of turn. Any player may activate
            // this ability."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Ribbon Snake");
            let l = pay(&mut t, P1, "2");
            run(&mut t, P1, s, "loses flying", &[]);
            assert!(all_tapped(&t, &l), "P1 paid");
            assert!(!t.obj_now(s).has_keyword(K::Flying));
            next_turn(&mut t);
            assert!(t.obj_now(s).has_keyword(K::Flying), "until end of turn");
        }),
        ("Zerapa Minotaur", || {
            // "{2}: This creature loses first strike until end of turn. Any player may
            // activate this ability."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Zerapa Minotaur");
            let l = pay(&mut t, P1, "2");
            run(&mut t, P1, s, "loses first strike", &[]);
            assert!(all_tapped(&t, &l), "P1 paid");
            assert!(!t.obj_now(s).has_keyword(K::FirstStrike));
            next_turn(&mut t);
            assert!(
                t.obj_now(s).has_keyword(K::FirstStrike),
                "until end of turn"
            );
        }),
        ("Adarkar Windform", || {
            // "{1}{S}: Target creature loses flying until end of turn." {S} needs mana from a
            // snow source; a noncreature isn't offered.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Adarkar Windform");
            pay(&mut t, P0, "1");
            t.battlefield(P0, "Snow-Covered Island");
            let a = t.battlefield(P1, "Serra Angel");
            let stone = t.battlefield(P1, "Mind Stone");
            act(&mut t, P0, s, "loses flying", &[ob(a)]).unwrap();
            offers(&t, P0, &[a, s], &[stone]);
            t.resolve_all();
            assert!(!t.obj_now(a).has_keyword(K::Flying));
            assert!(t.obj_now(s).has_keyword(K::Flying), "only the target");
            next_turn(&mut t);
            assert!(t.obj_now(a).has_keyword(K::Flying), "until end of turn");
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Adarkar Windform");
            pay(&mut t, P0, "1U");
            let a = t.battlefield(P1, "Serra Angel");
            assert!(
                refused(&mut t, P0, s, "loses flying", &[ob(a)]),
                "no snow mana"
            );
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2e_switch_and_set_power_toughness() {
    cr!("602.2", "613.4b", "613.4d", "514.2");
    let rows: &[Row] = &[
        ("Mannichi, the Fevered Dream", || {
            // "{1}{R}: Switch each creature's power and toughness until end of turn." Every
            // creature, P1's too; twice, back as it was; +1/+0 twice later still applies
            // before the switch (4/3 switched: 3/4); damage that wasn't lethal can become
            // lethal.
            ruling!(
                "Mannichi, the Fevered Dream",
                "Switching a creature's power and toughness twice (or any even number of times) effectively returns"
            );
            ruling!(
                "Mannichi, the Fevered Dream",
                "Effects that switch a creature's power and toughness apply after all other effects"
            );
            ruling!(
                "Mannichi, the Fevered Dream",
                "nonlethal damage dealt to a creature may become lethal"
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Mannichi, the Fevered Dream");
            pay(&mut t, P0, "1R1R");
            let w = t.battlefield(P0, "Craw Wurm");
            let whelp = t.battlefield(P1, "Dragon Whelp");
            let spider = t.battlefield(P1, "Giant Spider");
            let g = p1_source(&mut t);
            hit(&mut t, g, ob(spider), 3);
            assert!(t.on_battlefield(spider), "3 damage on a 2/4");
            run(&mut t, P0, s, "switch each creature", &[]);
            assert_eq!(t.pt(s), (2, 1));
            assert_eq!(t.pt(w), (4, 6));
            assert_eq!(t.pt(whelp), (3, 2), "P1's too");
            assert!(!t.on_battlefield(spider), "4/2 with 3 damage: destroyed");
            pay(&mut t, P1, "RR");
            run(&mut t, P1, whelp, "+1/+0", &[]);
            run(&mut t, P1, whelp, "+1/+0", &[]);
            assert_eq!(t.pt(whelp), (3, 4), "2/3 + 2/0 = 4/3, switched");
            run(&mut t, P0, s, "switch each creature", &[]);
            assert_eq!(t.pt(w), (6, 4), "twice: as it was");
            pay(&mut t, P0, "1R");
            run(&mut t, P0, s, "switch each creature", &[]);
            assert_eq!(t.pt(w), (4, 6), "three times");
            next_turn(&mut t);
            assert_eq!(t.pt(w), (6, 4), "until end of turn");
        }),
        ("Crag Puca", || {
            // "{U/R}: Switch this creature's power and toughness until end of turn." Only
            // itself; blue or red pays.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Crag Puca");
            pay(&mut t, P0, "URU");
            let w = t.battlefield(P0, "Craw Wurm");
            run(&mut t, P0, s, "switch", &[]);
            assert_eq!(t.pt(s), (4, 2));
            assert_eq!(t.pt(w), (6, 4), "only itself");
            run(&mut t, P0, s, "switch", &[]);
            assert_eq!(t.pt(s), (2, 4), "twice");
            run(&mut t, P0, s, "switch", &[]);
            next_turn(&mut t);
            assert_eq!(t.pt(s), (2, 4), "until end of turn");
        }),
        ("Flexible Waterbender", || {
            // "Waterbend {3}: This creature has base power and toughness 5/2 until end of
            // turn." Paid with one Wastes and two of P0's artifacts and creatures tapped (one
            // came under P0's control this turn); a +1/+1 counter still applies.
            ruling!(
                "Flexible Waterbender",
                "You can tap any untapped creature or artifact you control to pay a waterbend cost, even one you haven't controlled continuously"
            );
            let mut t = TestGame::new(2);
            let s = with_counters(&mut t, P0, "Flexible Waterbender", "+1/+1", 1);
            let l = pay(&mut t, P0, "1");
            let b = t.battlefield_sick(P0, "Grizzly Bears");
            let stone = t.battlefield(P0, "Mind Stone");
            let theirs = t.battlefield(P1, "Ornithopter");
            choose(&mut t, P0, &[b, stone]);
            run(&mut t, P0, s, "base power and toughness 5/2", &[]);
            assert_eq!(t.pt(s), (6, 3), "5/2 and the counter");
            assert!(all_tapped(&t, &l) && is_tapped(&t, b) && is_tapped(&t, stone));
            chose_among(&t, b, &[b, stone], &[theirs]);
            next_turn(&mut t);
            assert_eq!(t.pt(s), (3, 6), "until end of turn");
        }),
        ("Brokers Initiate", || {
            // "{4}{G/U}: This creature has base power and toughness 5/5 until end of turn."
            let mut t = TestGame::new(2);
            let s = with_counters(&mut t, P0, "Brokers Initiate", "+1/+1", 1);
            pay(&mut t, P0, "4G");
            run(&mut t, P0, s, "base power and toughness 5/5", &[]);
            assert_eq!(t.pt(s), (6, 6), "5/5 and the counter");
            next_turn(&mut t);
            assert_eq!(t.pt(s), (1, 5), "until end of turn");
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Brokers Initiate");
            pay(&mut t, P0, "4U");
            run(&mut t, P0, s, "base power", &[]);
            assert_eq!(t.pt(s), (5, 5), "blue pays the hybrid");
        }),
    ];
    run_rows(rows);
}
