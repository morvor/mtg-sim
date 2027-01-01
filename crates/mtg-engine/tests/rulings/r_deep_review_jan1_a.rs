//! Boards of the review of Jan 1 for provisional readings: Colossal Clone Master's copy of a
//! creature whose power an ability defines, once it loses its abilities and as it is copied
//! itself; and a daybound card under or over Gemrazer through a day and a night.

use crate::r_oct26_1_common::{cast_resolve, e};
use crate::r_p023_common::enter_copying;
use crate::r_s01_common::{supported, tokens};
use crate::r_s06_common::activate_containing;
use crate::r_s17_common::name_of;
use crate::rulesguru_common::mutate_onto;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn colossal_clone_masters_lhurgoyf_without_abilities_and_copied() {
    cr!("707.9a", "707.9d", "707.3", "604.3", "613.1f");
    interp!("copy-exception-ability-defining-power-and-toughness");
    ruling!(
        "Merfolk Trickster",
        "If its power and toughness are written as */*+1, it’s 0/1, and so on."
    );
    let mut t = TestGame::new(2);
    for _ in 0..3 {
        t.graveyard(P1, "Memnite");
    }
    let lhurgoyf = t.battlefield(P1, "Lhurgoyf");
    for land in ["Plains", "Island", "Swamp", "Mountain", "Forest", "Forest"] {
        t.battlefield(P0, land);
    }
    t.battlefield(P1, "Plains");
    t.battlefield(P1, "Island");
    t.g.recompute();
    assert_eq!(t.pt(lhurgoyf), (3, 4));
    // P0's six lands have five names.
    let copy = enter_copying(&mut t, P0, "Colossal Clone Master", lhurgoyf);
    assert_eq!(
        (name_of(&t, copy).as_str(), t.pt(copy)),
        ("Lhurgoyf", (5, 5))
    );
    // More creature cards in graveyards don't change it, another land does.
    t.graveyard(P0, "Memnite");
    t.graveyard(P0, "Memnite");
    t.g.recompute();
    assert_eq!((t.pt(lhurgoyf), t.pt(copy)), ((5, 6), (5, 5)));
    t.battlefield(P0, "Wastes");
    t.g.recompute();
    assert_eq!(t.pt(copy), (6, 6));
    // "It loses all abilities until end of turn.": the exception's too. What's left is the
    // copied "* / 1+*", with * as 0.
    let trickster = t.enter(P1, "Merfolk Trickster");
    t.answer_targets(P1, &[e(copy)]);
    t.resolve_all();
    t.g.recompute();
    assert!(t.on_battlefield(trickster));
    assert_eq!(t.pt(copy), (0, 1));
    // That isn't copied. A Clone has the ability and counts its own controller's lands;
    // Quicksilver Gargantuan is 7/7 and doesn't have it (707.9d).
    let clone = enter_copying(&mut t, P1, "Clone", copy);
    let gargantuan = enter_copying(&mut t, P1, "Quicksilver Gargantuan", copy);
    assert_eq!((t.pt(clone), t.pt(gargantuan)), ((2, 2), (7, 7)));
    assert_eq!(name_of(&t, gargantuan), "Lhurgoyf");
    t.advance_to(P1, Step::Upkeep);
    t.battlefield(P1, "Swamp");
    t.g.recompute();
    assert_eq!(t.pt(copy), (6, 6));
    assert_eq!((t.pt(clone), t.pt(gargantuan)), ((3, 3), (7, 7)));
}

#[test]
fn gemrazer_over_and_under_wing_shredder_through_a_day_and_a_night() {
    // All in one turn, as the untap step would change day and night too (732.2a). Cult of the
    // Waxing Moon: "Whenever a permanent you control transforms into a non-Human creature,
    // create a 2/2 green Wolf creature token."
    cr!("702.145b", "702.145e", "731.2i", "702.140e", "701.27f");
    interp!("merged-permanent-turns-with-day-and-night");
    ruling!(
        "Cult of the Waxing Moon",
        "if it transforms and is a creature without the creature type Human after transforming"
    );
    for name in [
        "Cult of the Waxing Moon",
        "The Celestus",
        "Unnatural Moonrise",
    ] {
        supported(name);
    }
    type Looks = (&'static str, (i32, i32), &'static str);
    // (On top or not; as it is by night, by day; Wolves after the day and after the night.)
    let boards: [(bool, Looks, Looks, [usize; 2]); 2] = [
        (
            true,
            ("Gemrazer", (4, 4), "Beast"),
            ("Gemrazer", (4, 4), "Beast"),
            [1, 2],
        ),
        (
            false,
            ("Wing Shredder", (3, 5), "Werewolf"),
            ("Bird Admirer", (1, 4), "Human Archer Werewolf"),
            [0, 1],
        ),
    ];
    for (on_top, night, day, wolves) in boards {
        let mut t = TestGame::new(2);
        t.g.set_day(false);
        let it = t.battlefield(P0, "Bird Admirer // Wing Shredder");
        t.settle();
        let cult = t.battlefield(P0, "Cult of the Waxing Moon");
        let celestus = t.battlefield(P0, "The Celestus");
        mutate_onto(&mut t, P0, "Gemrazer", "GGC", it, on_top);
        let check = |t: &TestGame, (name, pt, types): Looks, bound: &str, wolves: usize| {
            assert_eq!((name_of(t, it).as_str(), t.pt(it)), (name, pt));
            let c = &t.obj_now(it).chars;
            let subtypes: Vec<String> = c.subtypes.iter().map(|s| s.to_string()).collect();
            assert_eq!(subtypes.join(" "), types);
            let has = |k| c.has_keyword(k);
            assert!(has(KeywordKind::Trample) && has(KeywordKind::Reach));
            let texts = c.keywords().filter_map(|k| k.text.clone());
            let bounds: Vec<_> = texts.map(|x| x.to_lowercase()).collect();
            assert!(bounds.iter().any(|x| x == bound), "{bounds:?}");
            assert_eq!(bounds.iter().filter(|x| x.ends_with("bound")).count(), 1);
            assert_eq!(tokens(t, P0).len(), wolves, "on top: {on_top}");
        };
        check(&t, night, "nightbound", 0);
        // "{3}, {T}: If it's night, it becomes day."
        t.lands(P0, "Wastes", 3);
        activate_containing(&mut t, P0, celestus, "If it's night").expect("The Celestus");
        t.resolve_all();
        t.g.recompute();
        check(&t, day, "daybound", wolves[0]);
        // "It becomes night."
        cast_resolve(&mut t, P0, "Unnatural Moonrise", &[e(cult)]);
        t.g.recompute();
        check(&t, night, "nightbound", wolves[1]);
    }
}
