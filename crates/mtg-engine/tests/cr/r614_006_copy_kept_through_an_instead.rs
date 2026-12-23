//! CR 614.6, 616.1c, 707.5: a permanent entering as a copy of Lotus Vale, Heart of Yavimaya
//! or Mox Diamond gets that card's "If this land would enter, sacrifice ... instead. If you
//! do, put this land onto the battlefield.", which replaces its entering. The permanent that
//! effect puts onto the battlefield is still the copy (register
//! `instead-of-entering-keeps-the-copy`).

use mtg_engine::events::MoveCause;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::CardType;
use mtg_engine::*;

/// Puts P0's `copier` onto the battlefield from their hand, copying `original` (P1's
/// permanent, or a card in P1's graveyard), with `others` on P0's battlefield.
fn enter_copying(
    copier: &str,
    original: (&str, bool),
    others: &[&str],
) -> (TestGame, ObjectId, ObjectId) {
    let mut t = TestGame::new(2);
    let o = if original.1 {
        t.graveyard(P1, original.0)
    } else {
        t.battlefield(P1, original.0)
    };
    for l in others {
        t.battlefield(P0, l);
    }
    let id = t.hand(P0, copier);
    t.answer_choose(P0, &[Entity::Object(o)]);
    t.g.move_object(id, Zone::Battlefield, MoveCause::Effect, Some(P0));
    t.resolve_all();
    (t, id, o)
}

fn lands_of(t: &TestGame, p: PlayerId) -> usize {
    t.g.battlefield
        .iter()
        .filter(|i| t.g.obj(**i).controller == p && t.g.obj(**i).chars.is(CardType::Land))
        .count()
}

#[test]
fn vesuva_copying_lotus_vale_enters_as_lotus_vale_for_two_untapped_lands() {
    cr!("614.6", "614.12", "616.1c", "616.1f", "707.5");
    ruling!(
        "Vesuva",
        "Any \"As [this land] enters the battlefield\" or \"[This land] enters the battlefield with\" abilities of the copied land will also work."
    );
    ruling!(
        "Lotus Vale",
        "If you don't sacrifice the lands, Lotus Vale never enters"
    );
    interp!("instead-of-entering-keeps-the-copy");
    let (mut t, id, original) = enter_copying(
        "Vesuva",
        ("Lotus Vale", false),
        &["Plains", "Island", "Swamp"],
    );
    let now = t.g.current(id);
    assert!(t.on_battlefield(id), "{}", t.dump_log());
    assert_eq!(t.g.obj(now).chars.name.as_str(), "Lotus Vale");
    // Two of the three lands were sacrificed, once.
    assert_eq!(t.g.player(P0).graveyard.len(), 2, "{}", t.dump_log());
    assert_eq!(lands_of(&t, P0), 2);
    // "Enter tapped as a copy of any land": the copy effect has it enter tapped.
    assert!(t.g.obj(now).tapped);
    // It taps for three mana, as Lotus Vale does.
    t.g.obj_mut(now).tapped = false;
    let had = t.g.player(P0).mana_pool.mana.len();
    t.activate(P0, now, 0, &[]).unwrap();
    assert_eq!(t.g.player(P0).mana_pool.mana.len(), had + 3);
    assert_eq!(t.g.obj(original).chars.name.as_str(), "Lotus Vale");

    // With only one other untapped land it can't be paid: Vesuva never enters, and it's
    // Vesuva in the graveyard.
    let (t, id, _) = enter_copying("Vesuva", ("Lotus Vale", false), &["Plains"]);
    assert!(!t.on_battlefield(id));
    assert_eq!(t.obj_now(id).zone, Zone::Graveyard(P0));
    assert_eq!(t.obj_now(id).chars.name.as_str(), "Vesuva");
}

#[test]
fn vesuva_copying_heart_of_yavimaya_enters_as_it_for_a_forest() {
    cr!("614.6", "616.1c", "707.5");
    ruling!(
        "Heart of Yavimaya",
        "You have to sacrifice a forest before this card is put onto the battlefield, and no matter how it is put onto the battlefield."
    );
    interp!("instead-of-entering-keeps-the-copy");
    let (t, id, _) = enter_copying(
        "Vesuva",
        ("Heart of Yavimaya", false),
        &["Forest", "Forest", "Plains"],
    );
    assert!(t.on_battlefield(id), "{}", t.dump_log());
    assert_eq!(t.obj_now(id).chars.name.as_str(), "Heart of Yavimaya");
    assert!(t.obj_now(id).tapped);
    let gy: Vec<&str> =
        t.g.player(P0)
            .graveyard
            .iter()
            .map(|c| t.g.obj(*c).chars.name.as_str())
            .collect();
    assert_eq!(gy, ["Forest"]);

    let (t, id, _) = enter_copying("Vesuva", ("Heart of Yavimaya", false), &["Plains"]);
    assert_eq!(t.obj_now(id).zone, Zone::Graveyard(P0));
    assert_eq!(lands_of(&t, P0), 1);
}

#[test]
fn other_copiers_keep_their_copy_and_its_exceptions() {
    cr!("614.6", "616.1c", "707.5", "707.9b");
    ruling!(
        "Copy Land",
        "Any \"as [this land] enters the battlefield\" or \"[this land] enters the battlefield with\" abilities of the chosen permanent will also work."
    );
    ruling!(
        "Echoing Deeps",
        "Any \"as [this land] enters the battlefield\" or \"[this land] enters the battlefield with\" abilities of the chosen land card will also work."
    );
    interp!("instead-of-entering-keeps-the-copy");
    // Copy Land: no "tapped", so it enters untapped.
    let (t, id, _) = enter_copying("Copy Land", ("Lotus Vale", false), &["Plains", "Island"]);
    assert!(t.on_battlefield(id), "{}", t.dump_log());
    assert_eq!(t.obj_now(id).chars.name.as_str(), "Lotus Vale");
    assert!(!t.obj_now(id).tapped);
    // "except it's an enchantment in addition to its other types".
    assert!(t.obj_now(id).chars.is(CardType::Enchantment));
    assert!(t.obj_now(id).chars.is(CardType::Land));
    // Echoing Deeps: "except it's a Cave in addition to its other types".
    let (t, id, _) = enter_copying("Echoing Deeps", ("Lotus Vale", true), &["Plains", "Island"]);
    assert!(t.on_battlefield(id), "{}", t.dump_log());
    assert_eq!(t.obj_now(id).chars.name.as_str(), "Lotus Vale");
    assert!(t.obj_now(id).chars.has_subtype("Cave"));
    assert!(t.obj_now(id).tapped);
}

#[test]
fn a_copy_of_mox_diamond_is_put_onto_the_battlefield_as_mox_diamond() {
    cr!("614.6", "616.1c", "707.5");
    ruling!(
        "Sculpting Steel",
        "Any \"as enters\" or \"enters with\" abilities of the chosen artifact will also work."
    );
    ruling!(
        "Mox Diamond",
        "If you don't discard a land card, Mox Diamond never enters."
    );
    interp!("instead-of-entering-keeps-the-copy");
    for discard in [true, false] {
        let mut t = TestGame::new(2);
        let mox = t.battlefield(P1, "Mox Diamond");
        let land = t.hand(P0, "Wastes");
        let id = t.hand(P0, "Sculpting Steel");
        t.answer_choose(P0, &[Entity::Object(mox)]);
        t.answer_yes(P0, discard);
        t.answer_choose(P0, &[Entity::Object(land)]);
        t.g.move_object(id, Zone::Battlefield, MoveCause::Effect, Some(P0));
        t.resolve_all();
        assert_eq!(t.on_battlefield(id), discard, "{}", t.dump_log());
        if discard {
            assert_eq!(t.obj_now(id).chars.name.as_str(), "Mox Diamond");
        } else {
            assert_eq!(t.obj_now(id).zone, Zone::Graveyard(P0));
            assert_eq!(t.obj_now(id).chars.name.as_str(), "Sculpting Steel");
        }
    }
}

#[test]
fn a_token_copy_of_lotus_vale_is_put_onto_the_battlefield_if_the_lands_are_sacrificed() {
    cr!("614.6", "111.1", "707.5");
    ruling!(
        "Rite of Replication",
        "Any \"as [this creature] enters\" or \"[this creature] enters with\" abilities of the creature will also work."
    );
    interp!("instead-of-entering-keeps-the-copy");
    // Living Plane makes all lands creatures, so Rite of Replication can copy Lotus Vale.
    for untapped in [2, 1] {
        let mut t = TestGame::new(2);
        t.battlefield(P1, "Living Plane");
        let vale = t.battlefield(P1, "Lotus Vale");
        t.lands(P0, "Island", 6);
        let rite = t.hand(P0, "Rite of Replication");
        t.cast(P0, rite).target(vale).go();
        for (i, l) in t.named_on_battlefield("Island").into_iter().enumerate() {
            t.g.obj_mut(l).tapped = i >= untapped;
        }
        t.resolve_all();
        let vales = t.named_on_battlefield("Lotus Vale");
        let tokens: Vec<_> = vales.iter().filter(|v| t.g.obj(**v).is_token()).collect();
        let islands = t.named_on_battlefield("Island").len();
        if untapped == 2 {
            assert_eq!(tokens.len(), 1, "{}", t.dump_log());
            assert_eq!(t.g.obj(*tokens[0]).controller, P0);
            assert_eq!(islands, 4);
            assert_eq!(t.g.history.tokens_created.get(&P0), Some(&1));
        } else {
            assert!(tokens.is_empty(), "{}", t.dump_log());
        }
    }
}

#[test]
fn cursed_mirror_that_became_lotus_vale_as_it_enters_is_lotus_vale_until_end_of_turn() {
    // "As this artifact enters, you may have it become a copy of any creature on the
    // battlefield until end of turn, except it has haste."
    cr!("614.6", "614.12", "616.2", "707.9a");
    ruling!(
        "Cursed Mirror",
        "Any \"As [this creature] enters the battlefield\" or \"[This creature] enters the battlefield with\" abilities of the copied creature will also work."
    );
    interp!("instead-of-entering-keeps-the-copy");
    // Living Plane makes all lands creatures.
    for untapped in [2, 1] {
        let mut t = TestGame::new(2);
        t.battlefield(P1, "Living Plane");
        let vale = t.battlefield(P1, "Lotus Vale");
        t.lands(P0, "Plains", untapped);
        let mirror = t.hand(P0, "Cursed Mirror");
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[Entity::Object(vale)]);
        t.g.move_object(mirror, Zone::Battlefield, MoveCause::Effect, Some(P0));
        t.resolve_all();
        if untapped == 2 {
            assert!(t.on_battlefield(mirror), "{}", t.dump_log());
            let now = t.obj_now(mirror);
            assert_eq!(now.chars.name.as_str(), "Lotus Vale");
            assert!(now.chars.has_keyword(KeywordKind::Haste));
            assert!(!now.tapped);
            assert_eq!(t.named_on_battlefield("Plains").len(), 0);
            t.advance_to(P1, Step::Upkeep);
            assert_eq!(t.obj_now(mirror).chars.name.as_str(), "Cursed Mirror");
        } else {
            assert_eq!(t.obj_now(mirror).zone, Zone::Graveyard(P0));
            assert_eq!(t.obj_now(mirror).chars.name.as_str(), "Cursed Mirror");
        }
    }
}
