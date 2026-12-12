//! verified-gap-2 (chunk D): the remaining exile structures: exiling the source to shuffle
//! a creature into its owner's library, a modal exile-or-return, discover after an exile
//! cost, and Hanweir Battlements' meld. Each row checks where every card ended up, under
//! whose control, and each restriction.

use super::vg2d_common::*;
use mtg_engine::decision::Answer;
use mtg_engine::testing::*;
use mtg_engine::*;

#[test]
fn vg2d_exile_misc() {
    cr!("602.2", "406.2", "701.57a", "701.42a");
    let rows: &[Row] = &[
        ("Ominous Cemetery", || {
            // "{5}, {T}, Exile this land: Target creature's owner shuffles it into their
            // library." P1's creature under P0's control goes into P1's library.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Ominous Cemetery");
            pay(&mut t, P0, "5");
            let bear = owned_by(&mut t, P1, P0, "Grizzly Bears");
            let stone = t.battlefield(P1, "Mind Stone");
            act(&mut t, P0, s, "shuffles it", &[ob(bear)]).expect("activating");
            offers(&t, P0, &[bear], &[stone]);
            exiled(&t, s);
            t.resolve_all();
            assert_eq!(t.zone(bear), Zone::Library(P1));
            assert!(shuffled(&t, P1));
            assert!(!shuffled(&t, P0));
            libs(&t, &[30, 31]);
            kept(&t, &[stone]);
        }),
        ("Phoenix Down", || {
            // "{1}{W}, {T}, Exile this artifact: Choose one — • Return target creature
            // card with mana value 4 or less from your graveyard to the battlefield
            // tapped. • Exile target Skeleton, Spirit, or Zombie."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Phoenix Down");
            pay(&mut t, P0, "1W");
            let giant = t.graveyard(P0, "Hill Giant");
            let angel = t.graveyard(P0, "Serra Angel");
            let bolt = t.graveyard(P0, "Lightning Bolt");
            let theirs = t.graveyard(P1, "Hill Giant");
            t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![0]));
            act(&mut t, P0, s, "choose one", &[ob(giant)]).expect("activating");
            offers(&t, P0, &[giant], &[angel, bolt, theirs]);
            exiled(&t, s);
            t.resolve_all();
            assert!(t.on_battlefield(giant));
            assert!(is_tapped(&t, giant), "tapped");
            assert_eq!(t.obj_now(giant).controller, P0);
            // The second mode: each kind, in its own game.
            for want in ["Drudge Skeletons", "Hana Kami", "Walking Corpse"] {
                let mut t = TestGame::new(2);
                let s = t.battlefield(P0, "Phoenix Down");
                pay(&mut t, P0, "1W");
                let target = t.battlefield(P1, want);
                let decoy = t.battlefield(P1, "Dauthi Slayer");
                t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![1]));
                exiles(&mut t, P0, s, "choose one", target, &[], &[decoy]);
            }
        }),
        ("Ellie and Alan, Paleontologists", || {
            // "{T}, Exile a creature card from your graveyard: Discover X, where X is the
            // mana value of the exiled card. Activate only as a sorcery." Gray Ogre (mana
            // value 3, power 2): Hill Giant (4) and a Forest are passed over, the library's
            // Gray Ogre (3, not the power 2) put into P0's hand.
            ruling!(
                "Ellie and Alan, Paleontologists",
                "The only optional part of the ability is whether you cast the exiled card or put it into your hand."
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Ellie and Alan, Paleontologists");
            let bolt = t.graveyard(P0, "Lightning Bolt");
            let theirs = t.graveyard(P1, "Gray Ogre");
            assert!(
                refused(&mut t, P0, s, "discover x", &[]),
                "no creature card"
            );
            let ogre = t.graveyard(P0, "Gray Ogre");
            let top = stack(&mut t, P0, &["Hill Giant", "Forest", "Gray Ogre", "Island"]);
            p1_turn(&mut t);
            choose(&mut t, P0, &[ogre]);
            assert!(
                refused(&mut t, P0, s, "discover x", &[]),
                "only as a sorcery"
            );
            p0_main(&mut t);
            choose(&mut t, P0, &[ogre]);
            t.answer_yes(P0, false);
            run(&mut t, P0, s, "discover x", &[]);
            chose_among(&t, ogre, &[ogre], &[bolt, theirs]);
            exiled(&t, ogre);
            in_hand_of(&t, top[2], P0);
            let bottom = bottom_n(&t, P0, 2);
            assert!(bottom.contains(&t.g.current(top[0])));
            assert!(bottom.contains(&t.g.current(top[1])));
            assert_eq!(top_n(&t, P0, 1), vec![t.g.current(top[3])]);
        }),
        ("Buried Treasure", || {
            // "{5}, Exile this card from your graveyard: Discover 5. Activate only as a
            // sorcery." Craw Wurm (6) passed over; Serra Angel (5: "5 or less") cast
            // without paying.
            let mut t = TestGame::new(2);
            let s = t.graveyard(P0, "Buried Treasure");
            pay(&mut t, P0, "5");
            let top = stack(&mut t, P0, &["Craw Wurm", "Serra Angel"]);
            p1_turn(&mut t);
            assert!(
                refused(&mut t, P0, s, "discover 5", &[]),
                "only as a sorcery"
            );
            p0_main(&mut t);
            t.answer_yes(P0, true);
            run(&mut t, P0, s, "discover 5", &[]);
            exiled(&t, s);
            assert!(t.on_battlefield(top[1]), "cast");
            assert_eq!(bottom_n(&t, P0, 1), vec![t.g.current(top[0])]);
            assert_eq!(untapped_lands(&t, P0), 0, "{{5}} paid, the Angel free");
        }),
        ("Hanweir Battlements", || {
            // "{3}{R}{R}, {T}: If you both own and control this land and a creature named
            // Hanweir Garrison, exile them, then meld them into Hanweir, the Writhing
            // Township."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Hanweir Battlements");
            pay(&mut t, P0, "3RR");
            let g = t.battlefield(P0, "Hanweir Garrison");
            run(&mut t, P0, s, "meld them", &[]);
            let melded = t.named_on_battlefield("Hanweir, the Writhing Township");
            assert_eq!(melded.len(), 1, "melded");
            assert_eq!(t.obj_now(melded[0]).controller, P0);
            assert_eq!(t.pt(melded[0]), (7, 4));
            // (Both now follow to the melded permanent, CR 400.7.)
            assert_eq!(t.g.current(s), melded[0]);
            assert_eq!(t.g.current(g), melded[0]);
            assert!(t.named_on_battlefield("Hanweir Battlements").is_empty());
            assert!(t.named_on_battlefield("Hanweir Garrison").is_empty());
            // P0 controls a Garrison P1 owns: nothing happens.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Hanweir Battlements");
            pay(&mut t, P0, "3RR");
            let g = owned_by(&mut t, P1, P0, "Hanweir Garrison");
            run(&mut t, P0, s, "meld them", &[]);
            kept(&t, &[s, g]);
            assert!(t
                .named_on_battlefield("Hanweir, the Writhing Township")
                .is_empty());
        }),
    ];
    run_rows(rows);
}
