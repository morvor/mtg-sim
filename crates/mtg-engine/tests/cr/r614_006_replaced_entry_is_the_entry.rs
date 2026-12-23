//! CR 614.6: a permanent whose entering was replaced by an effect that puts it onto the
//! battlefield all the same (Mox Diamond's "you may discard a land card instead. If you do,
//! put this artifact onto the battlefield.") is the one the original instruction put there:
//! what else that instruction says about "it" applies to it (register
//! `replaced-entry-is-the-entry-as-modified`).

use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn an_unearthed_mox_diamond_gains_haste_and_is_exiled() {
    cr!("614.6", "702.84a");
    ruling!(
        "Mishra, Tamer of Mak Fawa",
        "Unearth grants haste to the permanent that's returned to the battlefield (even if it's not a creature card)."
    );
    ruling!(
        "Mishra, Tamer of Mak Fawa",
        "At the beginning of the next end step, a permanent returned to the battlefield with unearth is exiled."
    );
    interp!("replaced-entry-is-the-entry-as-modified");
    for wait in [true, false] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Mishra, Tamer of Mak Fawa");
        let mox = t.graveyard(P0, "Mox Diamond");
        t.hand(P0, "Forest");
        for l in ["Swamp", "Mountain", "Wastes"] {
            t.battlefield(P0, l);
        }
        // Its own ability, then the unearth Mishra gives it.
        t.activate(P0, mox, 1, &[]).unwrap();
        t.answer_yes(P0, true);
        t.resolve_all();
        assert!(t.on_battlefield(mox), "{}", t.dump_log());
        assert!(t.in_graveyard(P0, "Forest"));
        assert!(t.obj_now(mox).chars.has_keyword(KeywordKind::Haste));
        if wait {
            t.advance_to(P0, Step::End);
            t.resolve_all();
        } else {
            // "... or if it would leave the battlefield."
            let now = t.g.current(mox);
            t.g.destroy(now, None);
        }
        assert_eq!(t.zone(mox), Zone::Exile, "{}", t.dump_log());
    }
}

#[test]
fn a_warped_copy_of_mox_diamond_is_exiled() {
    cr!("614.6", "702.185a", "707.5");
    ruling!(
        "Sculpting Steel",
        "Any \"as enters\" or \"enters with\" abilities of the chosen artifact will also work."
    );
    interp!(
        "replaced-entry-is-the-entry-as-modified",
        "instead-of-entering-keeps-the-copy"
    );
    let mut t = TestGame::new(2);
    t.lands(P0, "Mountain", 3);
    // "Artifact cards and red creature cards in your hand have warp {2}{R}."
    t.battlefield(P0, "Tannuk, Steadfast Second");
    let original = t.battlefield(P1, "Mox Diamond");
    let steel = t.hand(P0, "Sculpting Steel");
    t.hand(P0, "Forest");
    t.cast(P0, steel)
        .method(CastMethod::Keyword(KeywordKind::Warp))
        .go();
    t.answer_choose(P0, &[Entity::Object(original)]);
    t.answer_yes(P0, true);
    t.resolve_all();
    assert!(t.on_battlefield(steel), "{}", t.dump_log());
    assert_eq!(t.obj_now(steel).chars.name.as_str(), "Mox Diamond");
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert_eq!(t.zone(steel), Zone::Exile, "{}", t.dump_log());
}

#[test]
fn a_lotus_vale_was_put_onto_the_battlefield_if_its_lands_were_sacrificed() {
    cr!("614.6");
    ruling!(
        "Cultivator Colossus",
        "The process is repeated until you decline to put a land card onto the battlefield."
    );
    interp!("replaced-entry-is-the-entry-as-modified");
    // "When this creature enters, you may put a land card from your hand onto the battlefield
    // tapped. If you do, draw a card and repeat this process."
    for untapped in [2, 1] {
        let mut t = TestGame::new(2);
        t.library_top(P0, "Shock");
        let forests = t.lands(P0, "Forest", 7);
        let vale = t.hand(P0, "Lotus Vale");
        let colossus = t.hand(P0, "Cultivator Colossus");
        t.cast(P0, colossus).go();
        for (i, l) in forests.into_iter().enumerate() {
            t.g.obj_mut(l).tapped = i >= untapped;
        }
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[Entity::Object(vale)]);
        t.resolve_all();
        let entered = untapped == 2;
        assert_eq!(t.on_battlefield(vale), entered, "{}", t.dump_log());
        assert_eq!(t.in_hand(P0, "Shock"), entered, "{}", t.dump_log());
    }
}

#[test]
fn a_mox_diamond_spell_that_resolved_was_cast() {
    cr!("614.6");
    ruling!(
        "Containment Priest",
        "Containment Priest's last ability won't affect any creatures that were cast"
    );
    ruling!(
        "Containment Priest",
        "If a noncreature card wasn't cast and is entering the battlefield as a creature (due to an effect such as that of March of the Machines), it will be exiled."
    );
    interp!("replaced-entry-is-the-entry-as-modified");
    // "Whenever another nontoken creature you control enters, if it wasn't cast, create a token
    // that's a copy of that creature ...", and "Whenever a creature enters, if it was cast,
    // exile it ...".
    for (watcher, cast) in [
        ("Containment Priest", true),
        ("Containment Priest", false),
        ("Preston, the Vanisher", true),
        ("Preston, the Vanisher", false),
        ("Mirror of Life Trapping", true),
        ("Mirror of Life Trapping", false),
    ] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "March of the Machines");
        t.battlefield(P0, "Glorious Anthem");
        t.battlefield(P0, watcher);
        let mox = t.hand(P0, "Mox Diamond");
        // The second one for the token copying it.
        t.hand(P0, "Forest");
        t.hand(P0, "Forest");
        if cast {
            t.cast(P0, mox).go();
        } else {
            t.lands(P0, "Island", 3);
            let spell = t.hand(P0, "Show and Tell");
            t.cast(P0, spell).go();
            // Each player may take part.
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[Entity::Object(mox)]);
        }
        t.answer_yes(P0, true);
        t.answer_yes(P0, true);
        t.resolve_all();
        let exiled = match watcher {
            "Containment Priest" => !cast,
            "Mirror of Life Trapping" => cast,
            _ => false,
        };
        let zone = if exiled {
            Zone::Exile
        } else {
            Zone::Battlefield
        };
        assert_eq!(t.zone(mox), zone, "{watcher} {cast}: {}", t.dump_log());
        let copies = usize::from(watcher == "Preston, the Vanisher" && !cast);
        let moxen = usize::from(!exiled) + copies;
        let there = t.named_on_battlefield("Mox Diamond").len();
        assert_eq!(there, moxen, "{watcher} {cast}: {}", t.dump_log());
    }
}
