//! verified-gap-2 (chunk A): activated abilities in the pumps-and-grants family with
//! effects of their own kind: lands and Auras that animate a land with a granted
//! ability (CR 613.1d/f, 611.2a), putting a creature card from hand onto the battlefield
//! with haste and a delayed sacrifice (CR 603.7), gaining control for as long as a
//! condition holds (CR 611.2b), an extra turn behind the city's blessing (CR 500.7,
//! 702.131), an emblem (CR 114), persist for a turn, and "all creatures gain trample".

use super::vg1b_common::last_offered;
use super::vg2a_common::*;
use mtg_engine::keywords::KeywordKind as K;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::Color;
use mtg_engine::*;

#[test]
fn vg2a_land_animation_with_granted_abilities() {
    cr!("602.2", "611.2a", "613.1d", "613.1f", "514.2");
    let rows: &[Row] = &[
        ("Genju of the Fens", || {
            // "Enchant Swamp / {2}: Until end of turn, enchanted Swamp becomes a 2/2 black
            // Spirit creature with '{B}: This creature gets +1/+1 until end of turn.' It's
            // still a land."
            let mut t = TestGame::new(2);
            let g = t.battlefield(P0, "Genju of the Fens");
            let sw = t.battlefield(P0, "Swamp");
            attach(&mut t, g, sw);
            let other = t.battlefield(P0, "Swamp");
            pay(&mut t, P0, "2B");
            act(&mut t, P0, g, "becomes", &[]).unwrap();
            t.resolve_all();
            let o = t.obj_now(sw);
            assert!(o.is_creature() && o.is(mtg_engine::types::CardType::Land));
            assert!(o.chars.has_subtype("Spirit") && o.chars.has_subtype("Swamp"));
            assert!(o.chars.colors.contains(Color::Black));
            assert_eq!(t.pt(sw), (2, 2));
            assert!(!t.obj_now(other).is_creature(), "only the enchanted Swamp");
            act(&mut t, P0, sw, "+1/+1", &[]).unwrap();
            t.resolve_all();
            assert_eq!(t.pt(sw), (3, 3), "its granted ability");
            next_turn(&mut t);
            assert!(!t.obj_now(sw).is_creature());
        }),
        ("Lavaclaw Reaches", || {
            // "{1}{B}{R}: Until end of turn, ~ becomes a 2/2 black and red Elemental
            // creature with '{X}: This creature gets +X/+0 until end of turn.' It's still
            // a land."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Lavaclaw Reaches");
            pay(&mut t, P0, "1BR");
            act(&mut t, P0, s, "becomes", &[]).unwrap();
            t.resolve_all();
            let o = t.obj_now(s);
            assert!(o.is_creature() && o.chars.has_subtype("Elemental"));
            assert!(o.chars.colors.contains(Color::Black) && o.chars.colors.contains(Color::Red));
            assert_eq!(t.pt(s), (2, 2));
            pay(&mut t, P0, "3");
            x_is(&mut t, P0, 3);
            // The granted ability (the third activated one: its text is also inside the
            // animating ability's).
            assert!(t.obj_now(s).chars.abilities[3].text.starts_with("{X}:"));
            t.activate(P0, s, 2, &[]).unwrap();
            t.resolve_all();
            assert_eq!(t.pt(s), (5, 2));
            next_turn(&mut t);
            assert!(!t.obj_now(s).is_creature());
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2a_put_from_hand_with_haste() {
    cr!("602.2", "603.7a", "603.7b", "702.10a", "208.1");
    let rows: &[Row] = &[
        ("Meek Attack", || {
            // "{1}{R}: You may put a creature card with total power and toughness 5 or
            // less from your hand onto the battlefield. That creature gains haste. At the
            // beginning of the next end step, sacrifice that creature."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Meek Attack");
            pay(&mut t, P0, "1R");
            let b = t.hand(P0, "Grizzly Bears");
            let w = t.hand(P0, "Craw Wurm");
            let l = t.hand(P0, "Forest");
            // Total 5 (3/2) is enough, 6 (3/3) isn't.
            let five = t.hand(P0, "Barony Vampire");
            let six = t.hand(P0, "Hill Giant");
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[Entity::Object(b)]);
            act(&mut t, P0, s, "onto the battlefield", &[]).unwrap();
            t.resolve_all();
            let c = last_offered(&t);
            assert!(c.contains(&Entity::Object(b)) && c.contains(&Entity::Object(five)));
            assert!(!c.contains(&Entity::Object(w)) && !c.contains(&Entity::Object(l)));
            assert!(!c.contains(&Entity::Object(six)));
            let bears = t.named_on_battlefield("Grizzly Bears")[0];
            assert!(t.obj_now(bears).has_keyword(K::Haste) && t.g.can_attack(bears));
            t.advance_to(P0, Step::End);
            t.resolve_all();
            assert!(t.in_graveyard(P0, "Grizzly Bears"), "sacrificed");
        }),
        ("Incandescent Soulstoke", || {
            // "{1}{R}, {T}: You may put an Elemental creature card from your hand onto the
            // battlefield. That creature gains haste until end of turn. Sacrifice it at the
            // beginning of the next end step."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Incandescent Soulstoke");
            pay(&mut t, P0, "1R");
            let e = t.hand(P0, "Water Elemental");
            let b = t.hand(P0, "Grizzly Bears");
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[Entity::Object(e)]);
            act(&mut t, P0, s, "onto the battlefield", &[]).unwrap();
            t.resolve_all();
            let c = last_offered(&t);
            assert!(c.contains(&Entity::Object(e)) && !c.contains(&Entity::Object(b)));
            let we = t.named_on_battlefield("Water Elemental")[0];
            assert!(t.obj_now(we).has_keyword(K::Haste) && t.g.can_attack(we));
            assert_eq!(t.pt(we), (6, 5), "its lord bonus");
            t.advance_to(P0, Step::End);
            t.resolve_all();
            assert!(t.in_graveyard(P0, "Water Elemental"), "sacrificed");
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2a_gain_control() {
    cr!("602.2", "611.2b", "115.1", "613.1b");
    let rows: &[Row] = &[
        ("Helm of Possession", || {
            // "{2}, {T}, Sacrifice a creature: Gain control of target creature for as long
            // as you control ~ and ~ remains tapped."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Helm of Possession");
            pay(&mut t, P0, "2");
            let fodder = t.battlefield(P0, "Grizzly Bears");
            let w = t.battlefield(P1, "Craw Wurm");
            let l = t.battlefield(P1, "Forest");
            act(&mut t, P0, s, "gain control", &[Entity::Object(w)]).unwrap();
            offers(&t, P0, &[w], &[l]);
            assert!(!t.on_battlefield(fodder), "sacrificed");
            t.resolve_all();
            assert_eq!(t.obj_now(w).controller, P0);
            next_turn(&mut t);
            assert_eq!(t.obj_now(w).controller, P0, "still tapped");
            t.g.untap(s);
            t.g.recompute();
            assert_eq!(t.obj_now(w).controller, P1, "untapped: control ends");
        }),
        ("Hivis of the Scale", || {
            // "{T}: Gain control of target Dragon for as long as you control Hivis and
            // Hivis remains tapped."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Hivis of the Scale");
            let d = t.battlefield(P1, "Shivan Dragon");
            let w = t.battlefield(P1, "Craw Wurm");
            act(&mut t, P0, s, "gain control", &[Entity::Object(d)]).unwrap();
            offers(&t, P0, &[d], &[w]);
            t.resolve_all();
            assert_eq!(t.obj_now(d).controller, P0);
            t.g.untap(s);
            t.g.recompute();
            assert_eq!(t.obj_now(d).controller, P1);
        }),
        ("Empress Galina", || {
            // "{U}{U}, {T}: Gain control of target legendary permanent. (This effect lasts
            // indefinitely.)"
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Empress Galina");
            pay(&mut t, P0, "UU");
            let j = t.battlefield(P1, "Jerrard of the Closed Fist");
            let w = t.battlefield(P1, "Craw Wurm");
            let land = t.battlefield(P1, "Shizo, Death's Storehouse");
            act(&mut t, P0, s, "gain control", &[Entity::Object(land)]).unwrap();
            offers(&t, P0, &[j, land], &[w]);
            t.resolve_all();
            assert_eq!(t.obj_now(land).controller, P0);
            t.g.untap(s);
            next_turn(&mut t);
            assert_eq!(t.obj_now(land).controller, P0, "indefinitely");
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2a_misc_grants() {
    cr!("602.2", "611.2a", "514.2", "114.1", "114.4", "702.79a", "702.131c", "500.7");
    let rows: &[Row] = &[
        ("Timestream Navigator", || {
            // "{2}{U}{U}, {T}, Put ~ on the bottom of its owner's library: Take an extra
            // turn after this one. Activate only if you have the city's blessing."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Timestream Navigator");
            pay(&mut t, P0, "2UU");
            t.g.players[1].has_citys_blessing = true;
            assert!(
                refused(&mut t, P0, s, "extra turn", &[]),
                "only your blessing counts"
            );
            t.g.players[0].has_citys_blessing = true;
            act(&mut t, P0, s, "extra turn", &[]).unwrap();
            let lib = &t.g.player(P0).library;
            assert_eq!(
                t.g.obj(lib[0]).chars.name,
                "Timestream Navigator",
                "on the bottom"
            );
            t.resolve_all();
            t.advance_to_step(Step::Upkeep);
            assert_eq!(t.g.turn.active, P0, "the extra turn");
        }),
        ("Garruk, Cursed Huntsman", || {
            // "−6: You get an emblem with 'Creatures you control get +3/+3 and have
            // trample.'"
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Garruk, Cursed Huntsman");
            add_counters(&mut t, s, "loyalty", 1);
            let b = t.battlefield(P0, "Grizzly Bears");
            let o = t.battlefield(P1, "Grizzly Bears");
            act(&mut t, P0, s, "emblem", &[]).unwrap();
            t.resolve_all();
            assert!(!t.on_battlefield(s), "0 loyalty");
            assert_eq!(t.pt(b), (5, 5));
            assert!(t.obj_now(b).has_keyword(K::Trample));
            assert_eq!(t.pt(o), (2, 2));
            let later = t.battlefield(P0, "Savannah Lions");
            next_turn(&mut t);
            assert_eq!(
                t.pt(later),
                (5, 4),
                "an emblem lasts; it covers later creatures"
            );
        }),
        ("Dusk Legion Sergeant", || {
            // "{1}{B}, Sacrifice ~: Each nontoken Vampire creature you control gains
            // persist until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Dusk Legion Sergeant");
            pay(&mut t, P0, "1B");
            let v = t.battlefield(P0, "Barony Vampire");
            let tok = token(&mut t, P0, "Barony Vampire");
            let theirs = t.battlefield(P1, "Barony Vampire");
            let b = t.battlefield(P0, "Grizzly Bears");
            act(&mut t, P0, s, "persist", &[]).unwrap();
            t.resolve_all();
            assert!(t.obj_now(v).has_keyword(K::Persist));
            for x in [tok, theirs, b] {
                assert!(!t.obj_now(x).has_keyword(K::Persist));
            }
            t.g.destroy(v, None);
            t.resolve_all();
            let back = t.named_on_battlefield("Barony Vampire");
            let mine: Vec<_> = back
                .iter()
                .filter(|id| t.obj_now(**id).controller == P0 && t.counters(**id, "-1/-1") == 1)
                .collect();
            assert_eq!(mine.len(), 1, "returned with a -1/-1 counter");
        }),
        ("Towering Titan", || {
            // "Sacrifice a creature with defender: All creatures gain trample until end of
            // turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Towering Titan");
            add_counters(&mut t, s, "+1/+1", 4);
            let b = t.battlefield(P0, "Grizzly Bears");
            let o = t.battlefield(P1, "Hill Giant");
            assert!(
                refused(&mut t, P0, s, "trample", &[]),
                "no creature with defender"
            );
            let wall = t.battlefield(P0, "Walking Wall");
            act(&mut t, P0, s, "trample", &[]).unwrap();
            assert!(!t.on_battlefield(wall) && t.on_battlefield(b));
            t.resolve_all();
            for x in [s, b, o] {
                assert!(t.obj_now(x).has_keyword(K::Trample), "all creatures");
            }
            next_turn(&mut t);
            assert!(!t.obj_now(o).has_keyword(K::Trample));
        }),
    ];
    run_rows(rows);
}
