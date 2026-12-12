//! CR 603.10a: abilities that trigger when a card leaves a graveyard look back in time: they
//! trigger "using ... the appearance of objects immediately prior to the event" (CR 603.10),
//! the card as it was in the graveyard, also when it leaves for the battlefield. A God
//! returned without enough devotion is a noncreature permanent, and Ojer Taq returns
//! transformed into a land, but each was a creature card as it left the graveyard. Found by
//! work item register-sweep-7: for a card leaving a graveyard for the battlefield, the
//! trigger condition was matched against the permanent, as an enters-the-battlefield one is
//! (CR 603.6a), so "one or more creature cards leave your graveyard" didn't trigger.

use super::r603_audit_common::supported;
use super::r800_common::*;
use mtg_engine::ability::*;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

#[test]
fn a_god_returned_as_a_noncreature_left_the_graveyard_as_a_creature_card() {
    cr!("603.10a", "603.10");
    ruling!(
        "Heliod, Sun-Crowned",
        "The type-changing ability that can make a God not be a creature functions only on the battlefield. It's always a creature card in other zones, regardless of your devotion to its color."
    );
    supported("Desecrated Tomb");
    supported("Syr Konrad, the Grim");
    supported("Heliod, Sun-Crowned");
    supported("Zombify");
    // P0's Desecrated Tomb ("Whenever one or more creature cards leave your graveyard,
    // create a 1/1 black Bat creature token with flying."), a "one or more" ability, and
    // Syr Konrad, the Grim ("Whenever another creature dies, or a creature card is put into
    // a graveyard from anywhere other than the battlefield, or a creature card leaves your
    // graveyard, Syr Konrad deals 1 damage to each opponent."), one matched event by event.
    // Zombify ("Return target creature card from your graveyard to the battlefield.")
    // returns Heliod, Sun-Crowned with P0's devotion to white below five: Heliod enters as
    // a noncreature enchantment, but both abilities trigger, once each. (So does Grizzly
    // Bears, as before.)
    for name in ["Heliod, Sun-Crowned", "Grizzly Bears"] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        t.battlefield(P0, "Desecrated Tomb");
        t.battlefield(P0, "Syr Konrad, the Grim");
        let card = t.graveyard(P0, name);
        t.lands(P0, "Swamp", 4);
        let zombify = t.hand(P0, "Zombify");
        t.cast(P0, zombify).target(Entity::Object(card)).go();
        t.resolve_all();
        let now = t.g.current(card);
        assert!(t.on_battlefield(now), "{name}");
        assert_eq!(
            t.g.obj(now).chars.is(CardType::Creature),
            name == "Grizzly Bears",
            "{name}"
        );
        assert_eq!(
            t.named_on_battlefield("Bat Token").len(),
            1,
            "{name}: {}",
            t.dump_log()
        );
        assert_eq!(t.life(P1), 19, "{name}: Syr Konrad's 1 damage");
    }
}

#[test]
fn ojer_taq_returning_transformed_left_the_graveyard_as_a_creature_card() {
    cr!("603.10a", "712.8a");
    supported("Desecrated Tomb");
    supported("Ojer Taq, Deepest Foundation");
    // Ojer Taq, Deepest Foundation ("When Ojer Taq dies, return it to the battlefield tapped
    // and transformed under its owner's control.") dies and returns as Temple of
    // Civilization, a land. As it left P0's graveyard it was a creature card (a
    // double-faced card has only its front face's characteristics there), so Desecrated
    // Tomb makes a Bat.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Desecrated Tomb");
    let ojer = t.battlefield(P0, "Ojer Taq, Deepest Foundation");
    apply(
        &mut t,
        P1,
        Effect::Destroy {
            what: Sel::Target(0),
            no_regen: false,
        },
        &[ojer],
    );
    t.settle();
    t.resolve_all();
    let now = t.g.current(ojer);
    assert!(t.on_battlefield(now));
    assert_eq!(t.g.obj(now).chars.name, "Temple of Civilization");
    assert_eq!(
        t.named_on_battlefield("Bat Token").len(),
        1,
        "{}",
        t.dump_log()
    );
}

#[test]
fn an_enters_from_a_graveyard_ability_still_sees_the_permanent() {
    cr!("603.6a", "603.10a");
    // The enters side, unchanged: "Whenever a creature enters from your graveyard" (an
    // enters-the-battlefield ability, CR 603.6a) looks at the permanent, so Heliod returned
    // as a noncreature doesn't trigger it, while Grizzly Bears does.
    for (name, triggers) in [("Heliod, Sun-Crowned", false), ("Grizzly Bears", true)] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        let watcher = custom_card(
            "Grave Watcher",
            "Enchantment",
            None,
            "Whenever a creature enters from your graveyard, you gain 3 life.",
        );
        t.custom(P0, watcher, Zone::Battlefield);
        let card = t.graveyard(P0, name);
        t.lands(P0, "Swamp", 4);
        let zombify = t.hand(P0, "Zombify");
        t.cast(P0, zombify).target(Entity::Object(card)).go();
        t.resolve_all();
        assert!(t.on_battlefield(t.g.current(card)), "{name}");
        assert_eq!(
            t.life(P0),
            20 + 3 * i32::from(triggers),
            "{name}: {}",
            t.dump_log()
        );
    }
}
