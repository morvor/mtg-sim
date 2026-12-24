//! CR 601.2g, 605.3a–b: a mana ability activated to pay a cost that has a player its
//! controller chooses add the mana gives it to the player paying, whose payment counts on
//! it. Found by the comparison with the clean-room costs reference (item diff-triage-1).

use mtg_engine::decision::Decision;
use mtg_engine::mana::ManaType;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// Whether `P0` was asked to choose a player since the `from`-th decision.
fn chose_a_player(t: &TestGame, from: usize) -> bool {
    t.asked()[from..].iter().any(|(p, d)| {
        *p == P0
            && matches!(d, Decision::ChooseEntities { prompt, .. } if prompt == "Choose a player")
    })
}

#[test]
fn mana_planned_for_a_payment_goes_to_the_player_paying() {
    cr!("106.4", "601.2g", "601.2h", "605.3a", "605.3b");
    interp!("planned-mana-goes-to-the-player-paying");
    // Each source with a spell only its mana can pay for.
    // Victory Chimes: "{T}: A player of your choice adds {C}."
    // Spectral Searchlight: "{T}: Choose a player. That player adds one mana of any color
    // they choose."
    // Valleymaker: "{T}, Sacrifice a Forest: Choose a player. That player adds {G}{G}{G}."
    for (source, forests, spell) in [
        ("Victory Chimes", 0, "Sol Ring"),
        ("Spectral Searchlight", 0, "Raging Goblin"),
        ("Valleymaker", 1, "Leatherback Baloth"),
    ] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, source);
        for _ in 0..forests {
            t.battlefield(P0, "Forest");
        }
        t.set_step(P0, Step::PrecombatMain);
        // An agent that would give the mana to P1 (as the random agent did).
        t.answer_choose(P0, &[Entity::Player(P1)]);
        let from = t.asked().len();
        let card = t.hand(P0, spell);
        let cast = t.cast_with(P0, card, &[]);
        assert!(cast.is_ok(), "{source}: {cast:?}");
        assert!(!chose_a_player(&t, from), "{source}");
        assert_eq!(t.g.player(P1).mana_pool.total(), 0, "{source}");
        t.resolve_all();
        assert_eq!(t.named_on_battlefield(spell).len(), 1, "{source}");
    }
}

#[test]
fn it_goes_to_the_player_paying_also_if_the_payment_needs_only_what_a_trigger_adds() {
    cr!("106.4", "601.2g", "605.4a");
    interp!("planned-mana-goes-to-the-player-paying");
    // Spectral Searchlight is a creature with March of the Machines ("Each noncreature artifact
    // is an artifact creature ..."), so Badgermole Cub ("Whenever you tap a creature for mana,
    // add an additional {G}.") adds the {G} that pays for Llanowar Elves.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "March of the Machines");
    t.battlefield(P0, "Badgermole Cub");
    let searchlight = t.battlefield(P0, "Spectral Searchlight");
    t.g.objects[searchlight.0 as usize].summoning_sick = false;
    t.set_step(P0, Step::PrecombatMain);
    t.answer_choose(P0, &[Entity::Player(P1)]);
    let from = t.asked().len();
    let elves = t.hand(P0, "Llanowar Elves");
    let cast = t.cast_with(P0, elves, &[]);
    assert!(cast.is_ok(), "{cast:?}");
    assert!(t.obj_now(searchlight).tapped);
    assert!(!chose_a_player(&t, from));
    // The mana the payment didn't need.
    assert_eq!(t.g.player(P0).mana_pool.total(), 1);
    assert_eq!(t.g.player(P1).mana_pool.total(), 0);
}

#[test]
fn a_player_with_priority_still_chooses_who_adds_the_mana() {
    cr!("106.4", "605.3a");
    interp!("planned-mana-goes-to-the-player-paying");
    let mut t = TestGame::new(2);
    let chimes = t.battlefield(P0, "Victory Chimes");
    t.set_step(P0, Step::PrecombatMain);
    t.answer_choose(P0, &[Entity::Player(P1)]);
    let from = t.asked().len();
    t.activate(P0, chimes, 0, &[]).unwrap();
    assert!(chose_a_player(&t, from));
    assert_eq!(t.g.player(P1).mana_pool.count(ManaType::C), 1);
    assert_eq!(t.g.player(P0).mana_pool.total(), 0);
}
