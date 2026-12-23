//! CR 614.13a: "While applying an effect that modifies how a permanent enters the
//! battlefield, you may have to choose a number of objects that will also change zones. You
//! can't choose the object that will become that permanent or any other object entering or
//! leaving any zone at the same time that object is entering." So too for an effect that
//! has the permanent enter only if something else is sacrificed or discarded: "If this land
//! would enter, sacrifice a Forest instead. If you do, put this land onto the battlefield"
//! (Heart of Yavimaya), "you may discard a land card instead" (Mox Diamond).

use crate::r506_common::{custom_card, custom_with};
use crate::r614_audit_common::{
    cast, mana_for, obj, option_index, pick_replacements, replacement_choices, supported,
};
use mtg_data::{cr, interp, ruling};
use mtg_engine::ability::*;
use mtg_engine::decision::Decision;
use mtg_engine::events::MoveCause;
use mtg_engine::object::Zone;
use mtg_engine::replacement::{EtbInfo, MoveEv};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::{counters, CardType};
use mtg_engine::*;

/// Puts `cards` onto the battlefield at the same time under P0's control.
fn enter_together(t: &mut TestGame, cards: &[ObjectId]) {
    let moves = cards
        .iter()
        .map(|c| MoveEv {
            obj: *c,
            to: Zone::Battlefield,
            pos: LibraryPosition::Top,
            cause: MoveCause::Effect,
            by: Some(P0),
            etb: EtbInfo {
                controller: Some(P0),
                ..Default::default()
            },
            source: None,
        })
        .collect();
    t.g.move_objects(moves);
}

/// The names of the objects P0 was offered in the choices whose prompt contains `prompt`.
fn offered(t: &TestGame, prompt: &str) -> Vec<Vec<String>> {
    t.asked()
        .iter()
        .filter_map(|(p, d)| match d {
            Decision::ChooseEntities {
                prompt: q,
                candidates,
                ..
            } if *p == P0 && q.contains(prompt) => Some(
                candidates
                    .iter()
                    .filter_map(|e| e.object())
                    .map(|o| t.g.obj(o).chars.name.to_string())
                    .collect(),
            ),
            _ => None,
        })
        .collect()
}

/// `devourer` and Heart of Yavimaya enter together, the effect of `first` applied first,
/// `devour` and `forest` chosen for them. Returns the devourer's +1/+1 counters.
fn devourer_and_heart(
    t: &mut TestGame,
    devourer: &str,
    first: &str,
    devour: &[ObjectId],
    forest: ObjectId,
) -> u32 {
    supported(devourer);
    supported("Heart of Yavimaya");
    let creature = t.graveyard(P0, devourer);
    let heart = t.graveyard(P0, "Heart of Yavimaya");
    pick_replacements(t, P0, &[usize::from(first == "Heart of Yavimaya")]);
    let devoured: Vec<Entity> = devour.iter().map(|o| obj(*o)).collect();
    if first == "Heart of Yavimaya" {
        t.answer_choose(P0, &[obj(forest)]);
        t.answer_choose(P0, &devoured);
    } else {
        t.answer_choose(P0, &devoured);
        t.answer_choose(P0, &[obj(forest)]);
    }
    enter_together(t, &[creature, heart]);
    let orders: Vec<Vec<String>> = replacement_choices(t)
        .into_iter()
        .map(|(_, options)| options)
        .collect();
    assert_eq!(orders.len(), 1);
    assert_eq!(option_index(&orders[0], "Heart of Yavimaya"), 1);
    let creature = t.named_on_battlefield(devourer);
    t.counters(creature[0], counters::PLUS1)
}

#[test]
fn a_forest_devoured_by_a_creature_entering_too_isnt_sacrificed_for_heart_of_yavimaya() {
    cr!("614.13a", "614.12", "702.82a");
    // "Devour land 3".
    ruling!(
        "Famished Worldsire",
        "It allows you to sacrifice lands rather than creatures, but otherwise functions identically to devour."
    );
    let worldsire = "Famished Worldsire";
    // P0 controls one Forest: it feeds the Worldsire or lets Heart enter, not both.
    let mut t = TestGame::new(2);
    let forest = t.battlefield(P0, "Forest");
    let fed = devourer_and_heart(&mut t, worldsire, worldsire, &[forest], forest);
    assert_eq!(fed, 3);
    assert!(t.in_graveyard(P0, "Heart of Yavimaya"), "{}", t.dump_log());

    let mut t = TestGame::new(2);
    let forest = t.battlefield(P0, "Forest");
    let fed = devourer_and_heart(&mut t, worldsire, "Heart of Yavimaya", &[forest], forest);
    assert_eq!(fed, 0);
    assert_eq!(t.named_on_battlefield("Heart of Yavimaya").len(), 1);

    // With two Forests, one is left for Heart, and it's the only one offered.
    let mut t = TestGame::new(2);
    let forests = t.lands(P0, "Forest", 2);
    let fed = devourer_and_heart(&mut t, worldsire, worldsire, &forests[..1], forests[1]);
    assert_eq!(fed, 3);
    assert_eq!(t.named_on_battlefield("Heart of Yavimaya").len(), 1);
    assert_eq!(t.named_on_battlefield("Forest").len(), 0);
}

#[test]
fn a_creature_devoured_by_a_creature_entering_too_isnt_returned_for_rescuer_sphinx() {
    // "As this creature enters, you may return a nonland permanent you control to its
    // owner's hand. If you do, this creature enters with a +1/+1 counter on it."
    cr!("614.13a", "702.82a");
    ruling!(
        "Rescuer Sphinx",
        "you can’t return that permanent. You may choose only permanents that are already on the battlefield."
    );
    supported("Rescuer Sphinx");
    supported("Thunder-Thrash Elder");
    for bears in [1, 2] {
        let mut t = TestGame::new(2);
        let bears: Vec<ObjectId> = (0..bears)
            .map(|_| t.battlefield(P0, "Grizzly Bears"))
            .collect();
        let elder = t.graveyard(P0, "Thunder-Thrash Elder");
        let sphinx = t.graveyard(P0, "Rescuer Sphinx");
        pick_replacements(&mut t, P0, &[0]);
        t.answer_choose(P0, &[obj(bears[0])]);
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[obj(bears[bears.len() - 1])]);
        enter_together(&mut t, &[elder, sphinx]);
        let elder = t.named_on_battlefield("Thunder-Thrash Elder")[0];
        let sphinx = t.named_on_battlefield("Rescuer Sphinx")[0];
        assert_eq!(t.counters(elder, counters::PLUS1), 3, "{}", t.dump_log());
        let returned = u32::from(bears.len() == 2);
        assert_eq!(t.counters(sphinx, counters::PLUS1), returned);
        let choices = vec![vec!["Grizzly Bears"]; returned as usize];
        assert_eq!(offered(&t, "return"), choices);
        assert_eq!(t.in_hand(P0, "Grizzly Bears"), returned == 1);
        assert!(t.in_graveyard(P0, "Grizzly Bears"));
    }
}

#[test]
fn a_forest_devoured_isnt_sacrificed_for_a_land_that_may_enter_with_it_either() {
    // Mox Diamond's choice with a sacrifice as its cost (no card has it).
    cr!("614.13a");
    let grove = custom_card(
        "Probe Grove 614",
        "Land",
        None,
        "If ~ would enter, you may sacrifice a Forest instead. If you do, put ~ onto the battlefield. If you don't, put it into its owner's graveyard.",
    );
    for forests in [1, 2] {
        let mut t = TestGame::new(2);
        let forests = t.lands(P0, "Forest", forests);
        let worldsire = t.graveyard(P0, "Famished Worldsire");
        let grove = t.custom(P0, grove.clone(), Zone::Graveyard(P0));
        pick_replacements(&mut t, P0, &[0]);
        t.answer_choose(P0, &[obj(forests[0])]);
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[obj(forests[forests.len() - 1])]);
        enter_together(&mut t, &[worldsire, grove]);
        let worldsire = t.named_on_battlefield("Famished Worldsire")[0];
        assert_eq!(t.counters(worldsire, counters::PLUS1), 3);
        let entered = t.named_on_battlefield("Probe Grove 614").len();
        assert_eq!(entered, forests.len() - 1, "{}", t.dump_log());
        assert!(t.named_on_battlefield("Forest").is_empty());
    }
}

#[test]
fn a_land_that_its_own_effect_put_onto_the_battlefield_isnt_devoured_by_a_creature_entering_too() {
    cr!("614.13a", "400.7", "702.82a");
    ruling!(
        "Thunder-Thrash Elder",
        "You may sacrifice only creatures that are already on the battlefield. If a creature with devour and another creature are entering under your control at the same time, the creature with devour can't devour that other creature."
    );
    // "Devour land 3", and "Devour 3" with every land a creature.
    for (devourer, plane) in [
        ("Famished Worldsire", None),
        ("Thunder-Thrash Elder", Some("Nature's Revolt")),
    ] {
        let mut t = TestGame::new(2);
        if let Some(plane) = plane {
            t.battlefield(P0, plane);
        }
        let forest = t.battlefield(P0, "Forest");
        let plains = t.lands(P0, "Plains", 2);
        let heart = "Heart of Yavimaya";
        let fed = devourer_and_heart(&mut t, devourer, heart, &plains[..1], forest);
        assert_eq!(offered(&t, "devour"), vec![vec!["Plains", "Plains"]]);
        assert_eq!(fed, 3, "{}", t.dump_log());
        assert_eq!(t.named_on_battlefield(heart).len(), 1);
    }
}

#[test]
fn a_land_entering_with_mox_diamond_isnt_discarded_for_it() {
    cr!("614.13a");
    interp!("as-enters-choices-that-move-nothing-may-take-leaving-objects");
    supported("Mox Diamond");
    // Dryad Arbor, a land card, and Mox Diamond enter from P0's hand at the same time.
    for other in [false, true] {
        let mut t = TestGame::new(2);
        let mox = t.hand(P0, "Mox Diamond");
        let arbor = t.hand(P0, "Dryad Arbor");
        if other {
            t.hand(P0, "Forest");
        }
        t.answer_yes(P0, true);
        enter_together(&mut t, &[mox, arbor]);
        assert_eq!(t.named_on_battlefield("Dryad Arbor").len(), 1);
        assert_eq!(
            t.named_on_battlefield("Mox Diamond").len(),
            usize::from(other)
        );
        assert_eq!(t.in_graveyard(P0, "Forest"), other, "{}", t.dump_log());
    }
}

/// P0 discards Loxodon Smiter ("If a spell or ability an opponent controls causes you to
/// discard this card, put it onto the battlefield instead of putting it into your
/// graveyard") and a land to P1's Mind Rot, and the Smiter enters as a copy of Mox Diamond
/// (Infinite Reflection on one that Ensoul Artifact made a creature), with a Plains left in
/// P0's hand or not.
fn moxodon(t: &mut TestGame, plains: bool) {
    for name in ["Loxodon Smiter", "Infinite Reflection", "Ensoul Artifact"] {
        supported(name);
    }
    let mox = t.battlefield(P0, "Mox Diamond");
    for name in ["Ensoul Artifact", "Infinite Reflection"] {
        let aura = t.battlefield(P0, name);
        t.g.attach(aura, obj(mox));
        t.g.recompute();
    }
    t.settle();
    let smiter = t.hand(P0, "Loxodon Smiter");
    let forest = t.hand(P0, "Forest");
    if plains {
        t.hand(P0, "Plains");
    }
    t.set_step(P1, Step::PrecombatMain);
    t.answer_choose(P0, &[obj(smiter), obj(forest)]);
    t.answer_yes(P0, true);
    cast(t, P1, "Mind Rot", &[Entity::Player(P0)]);
    t.resolve_all();
    assert!(t.in_graveyard(P0, "Forest"));
}

#[test]
fn a_land_discarded_with_a_card_isnt_discarded_again_for_its_entering() {
    // An official answer to this very question (Callum Milne, Rules NetRep, August 4, 2015,
    // https://apps.magicjudges.org/forum/topic/19866/): "The land has already been chosen
    // to be discarded to Mind Rot, and so cannot also be chosen to be discarded for the
    // Moxodon's ability. Norin will have to discard some other land card if he wants to
    // keep the Moxodon; if Norin does not have another land card he's willing to discard,
    // he's going to be unable to fill the Moxodon's requirement and end up with nothing on
    // the battlefield and both a land and Smiter in the graveyard."
    cr!("614.13a");
    interp!("as-enters-choices-that-move-nothing-may-take-leaving-objects");
    let mut t = TestGame::new(2);
    moxodon(&mut t, false);
    assert!(t.in_graveyard(P0, "Loxodon Smiter"), "{}", t.dump_log());
    assert_eq!(t.named_on_battlefield("Mox Diamond").len(), 1);

    let mut t = TestGame::new(2);
    moxodon(&mut t, true);
    assert!(t.in_graveyard(P0, "Plains"), "{}", t.dump_log());
    assert!(!t.in_graveyard(P0, "Loxodon Smiter"));
    assert_eq!(t.named_on_battlefield("Mox Diamond").len(), 2);
}

#[test]
fn what_an_effect_does_once_the_permanents_have_entered_can_choose_them() {
    // "That player instead puts that land onto the battlefield then sacrifices a land of
    // their choice": the sacrifice comes after the lands entered.
    ruling!(
        "Land Equilibrium",
        "If an opponent puts a land onto the battlefield under their own control, they may sacrifice that same land."
    );
    cr!("614.13a", "614.6");
    supported("Land Equilibrium");
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Land Equilibrium");
    mana_for(&mut t, P0, "Lightning Bolt");
    let plains = t.graveyard(P0, "Plains");
    let island = t.graveyard(P0, "Island");
    enter_together(&mut t, &[plains, island]);
    let mut first = offered(&t, "sacrifice")[0].clone();
    first.sort();
    assert_eq!(first, ["Island", "Mountain", "Plains"], "{}", t.dump_log());

    // So too when it's the land's own effect that does (no card has it): "If this land
    // would enter, instead put it onto the battlefield, then sacrifice a land."
    let effect = Effect::seq(vec![
        Effect::Move {
            what: Sel::This,
            to: Destination::battlefield(),
        },
        Effect::Sacrifice {
            who: PlayerRef::You,
            filter: Filter::Type(CardType::Land),
            count: Value::Const(1),
        },
    ]);
    let def = ReplacementDef {
        event: ReplacementEvent::EntersBattlefield(Filter::Source),
        action: ReplacementAction::Instead(Box::new(effect)),
        self_replacement: false,
        optional: false,
    };
    let ability = AbilityDef::new(
        AbilityKind::Static(StaticAbility::new(StaticEffect::Replacement(def))),
        "",
    );
    let quicksand = custom_with("Probe Quicksand 614", "Land", None, vec![ability]);
    let mut t = TestGame::new(2);
    let quicksand = t.custom(P0, quicksand, Zone::Graveyard(P0));
    enter_together(&mut t, &[quicksand]);
    assert_eq!(t.g.history.sacrificed.len(), 1, "{}", t.dump_log());
    assert!(t.in_graveyard(P0, "Probe Quicksand 614"));
}

#[test]
fn an_effect_replacing_a_death_can_choose_a_creature_that_would_die_at_the_same_time() {
    // 614.13a is about effects that modify how a permanent enters. (No card has this one.)
    cr!("614.13a", "614.6");
    let ward = custom_card(
        "Probe Ward 614",
        "Enchantment",
        None,
        "If a creature you control would die, instead put a +1/+1 counter on a creature you control.",
    );
    let mut t = TestGame::new(2);
    t.custom(P0, ward, Zone::Battlefield);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let giant = t.battlefield(P0, "Hill Giant");
    t.answer_choose(P0, &[obj(giant)]);
    t.answer_choose(P0, &[obj(bears)]);
    cast(&mut t, P0, "Day of Judgment", &[]);
    t.resolve_all();
    // Neither dies, so each can get the counter put instead of the other's death.
    let offered = offered(&t, "Choose");
    assert_eq!(offered, [["Grizzly Bears", "Hill Giant"]; 2]);
    assert_eq!([t.pt(bears), t.pt(giant)], [(3, 3), (4, 4)]);
}
