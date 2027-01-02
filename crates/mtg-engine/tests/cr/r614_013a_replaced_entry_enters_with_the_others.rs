//! CR 614.13a: "You can’t choose the object that will become that permanent or any other
//! object entering or leaving any zone at the same time that object is entering." A permanent
//! an effect that replaced its entering put onto the battlefield (Lotus Vale's "If this land
//! would enter, sacrifice two untapped lands instead. If you do, put this land onto the
//! battlefield.", Mox Diamond's) enters at the same time as the others of its event (register
//! `replaced-entry-is-the-entry-as-modified`), and what's sacrificed or discarded for it is
//! still there as the others' effects are applied (`entries-worked-out-before-anything-moves`).

use mtg_engine::decision::{Answer, Decision};
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// The names of what each choice among objects asked since `from` whose prompt has `prompt`
/// in it offered.
fn offered(t: &TestGame, from: usize, prompt: &str) -> Vec<Vec<String>> {
    t.offered_since(from)
        .iter()
        .filter_map(|(_, d)| match d {
            Decision::ChooseEntities {
                candidates,
                prompt: s,
                ..
            } if s.contains(prompt) => Some(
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

/// P0's Splendid Reclamation returns `cards` from their graveyard ("Return all land cards from
/// your graveyard to the battlefield tapped."), the first one's replacement effect applied
/// first, with the lands `untapped` left untapped. Returns the number of questions asked
/// before it resolved.
fn reclaim(t: &mut TestGame, cards: &[&str], untapped: &[&str]) -> (Vec<ObjectId>, usize) {
    let ids = cards.iter().map(|c| t.graveyard(P0, c)).collect();
    let forests = t.lands(P0, "Forest", 4);
    let others: Vec<ObjectId> = untapped.iter().map(|l| t.battlefield(P0, l)).collect();
    let spell = t.hand(P0, "Splendid Reclamation");
    t.cast(P0, spell).go();
    for l in forests {
        t.g.obj_mut(l).tapped = true;
    }
    for l in others {
        t.g.obj_mut(l).tapped = false;
    }
    let from = t.asked().len();
    t.resolve_all();
    (ids, from)
}

/// Ugin, the Spirit Dragon's −10 puts `cards` from P0's hand onto the battlefield, the first
/// one's replacement effect applied first, with the cards `kept` and seven Shocks also in it.
fn ugin_puts(t: &mut TestGame, cards: &[&str], kept: &[&str]) -> (Vec<ObjectId>, usize) {
    for _ in 0..7 {
        t.library_top(P0, "Shock");
    }
    let ugin = t.battlefield(P0, "Ugin, the Spirit Dragon");
    t.g.add_counters(Entity::Object(ugin), "loyalty", 10, None);
    let ids: Vec<ObjectId> = cards.iter().map(|c| t.hand(P0, c)).collect();
    for c in kept {
        t.hand(P0, c);
    }
    t.activate(P0, ugin, 2, &[]).unwrap();
    let chosen: Vec<Entity> = ids.iter().map(|o| Entity::Object(*o)).collect();
    t.answer_choose(P0, &chosen);
    let from = t.asked().len();
    t.resolve_all();
    (ids, from)
}

#[test]
fn vesuva_cant_copy_a_land_entering_with_it() {
    cr!("614.13a", "614.12a");
    ruling!(
        "Vesuva",
        "If Vesuva somehow enters the battlefield at the same time as another land, Vesuva can't become a copy of that land. You may choose only a land that's already on the battlefield."
    );
    interp!(
        "replaced-entry-is-the-entry-as-modified",
        "entries-worked-out-before-anything-moves"
    );
    // Lotus Vale's effect is applied first: it isn't on the battlefield yet, and the two lands
    // to be sacrificed for it still are.
    let mut t = TestGame::new(2);
    let (ids, from) = reclaim(
        &mut t,
        &["Lotus Vale", "Vesuva"],
        &["Plains", "Island", "Swamp"],
    );
    assert!(t.on_battlefield(ids[0]), "{}", t.dump_log());
    let copy = offered(&t, from, "object to copy");
    assert_eq!(copy.len(), 1);
    assert_eq!(
        copy[0].len(),
        7,
        "four Forests and the three others: {copy:?}"
    );
    assert!(!copy[0].contains(&"Lotus Vale".to_string()), "{copy:?}");

    // Nor another Vesuva, on the battlefield as a copy of an opponent's Lotus Vale.
    let mut t = TestGame::new(2);
    let vale = t.battlefield(P1, "Lotus Vale");
    t.answer_choose(P0, &[Entity::Object(vale)]);
    let (ids, from) = reclaim(&mut t, &["Vesuva", "Vesuva"], &["Plains", "Island"]);
    let vales = t.named_on_battlefield("Lotus Vale");
    assert_eq!(vales.len(), 2, "{}", t.dump_log());
    assert!(ids.iter().any(|v| vales.contains(&t.g.current(*v))));
    let copy: Vec<usize> = offered(&t, from, "object to copy")
        .iter()
        .map(|c| c.iter().filter(|n| *n == "Lotus Vale").count())
        .collect();
    assert_eq!(copy, [1, 1], "only the opponent's");
}

#[test]
fn lotus_vales_entering_together_dont_sacrifice_each_other() {
    cr!("614.13a", "614.6");
    interp!("replaced-entry-is-the-entry-as-modified");
    // Two untapped lands are enough for one of them.
    let mut t = TestGame::new(2);
    let (ids, _) = reclaim(&mut t, &["Lotus Vale", "Lotus Vale"], &["Plains", "Island"]);
    assert!(t.on_battlefield(ids[0]), "{}", t.dump_log());
    assert_eq!(t.zone(ids[1]), Zone::Graveyard(P0));
    assert!(t.named_on_battlefield("Plains").is_empty());
    assert!(t.named_on_battlefield("Island").is_empty());
}

#[test]
fn a_lotus_vale_isnt_paid_for_with_lands_devoured_by_what_enters_with_it() {
    cr!("614.13a", "702.82a");
    // "Devour land 3 (As this creature enters, you may sacrifice any number of lands. ...)":
    // the lands chosen are changing zones already, though they're sacrificed later, all
    // together.
    let mut t = TestGame::new(2);
    let ugin = t.battlefield(P0, "Ugin, the Spirit Dragon");
    t.g.add_counters(Entity::Object(ugin), "loyalty", 10, None);
    let forests = t.lands(P0, "Forest", 2);
    t.lands(P0, "Plains", 2);
    for _ in 0..7 {
        t.library_top(P0, "Shock");
    }
    let worldsire = t.hand(P0, "Famished Worldsire");
    let vale = t.hand(P0, "Lotus Vale");
    t.activate(P0, ugin, 2, &[]).unwrap();
    t.answer_choose(P0, &[Entity::Object(worldsire), Entity::Object(vale)]);
    let devoured: Vec<Entity> = forests.iter().map(|l| Entity::Object(*l)).collect();
    t.answer_choose(P0, &devoured);
    let from = t.asked().len();
    t.resolve_all();
    assert_eq!(offered(&t, from, "devour").len(), 1);
    let paid = offered(&t, from, "Choose permanents to sacrifice");
    assert_eq!(paid, [["Plains", "Plains"]]);
    assert!(t.on_battlefield(vale), "{}", t.dump_log());
    assert_eq!(t.counters(worldsire, "+1/+1"), 6);
}

#[test]
fn what_enters_with_a_permanent_isnt_sacrificed_or_given_a_counter_as_it_enters() {
    cr!("614.13a", "702.82a");
    ruling!(
        "Shimatsu the Bloodcloaked",
        "You sacrifice the permanents before Shimatsu enters, so you can't sacrifice any creatures that enter at the same time it does."
    );
    ruling!(
        "Caprichrome",
        "They can't devour each other, themselves, or any other objects entering the battlefield at the same time."
    );
    ruling!(
        "Phylactery Lich",
        "If Phylactery Lich and an artifact are entering the battlefield under your control at the same time, you can’t put a phylactery counter on that artifact."
    );
    interp!("replaced-entry-is-the-entry-as-modified");
    let mut t = TestGame::new(2);
    t.lands(P0, "Plains", 3);
    let (ids, from) = ugin_puts(&mut t, &["Lotus Vale", "Shimatsu the Bloodcloaked"], &[]);
    assert!(t.on_battlefield(ids[0]), "{}", t.dump_log());
    let choices = offered(&t, from, "Choose");
    // The lands for Lotus Vale, then what Shimatsu may take: Ugin was sacrificed or still
    // has its loyalty, and one Plains is left.
    let last = choices.last().unwrap();
    assert!(last.contains(&"Plains".to_string()), "{choices:?}");
    assert!(!last.contains(&"Lotus Vale".to_string()), "{choices:?}");

    for other in ["Caprichrome", "Phylactery Lich"] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Sol Ring");
        t.battlefield(P0, "Ornithopter");
        t.answer_yes(P0, true);
        let (ids, from) = ugin_puts(&mut t, &["Mox Diamond", other], &["Forest"]);
        assert!(t.on_battlefield(ids[0]), "{}", t.dump_log());
        let choices = offered(&t, from, "");
        let last = choices.last().unwrap();
        assert_eq!(last, &["Sol Ring", "Ornithopter"], "{other}: {choices:?}");
    }
}

#[test]
fn lands_entering_with_a_permanent_arent_among_all_lands_it_sacrifices() {
    cr!("614.12a", "614.6");
    ruling!(
        "Overlaid Terrain",
        "You sacrifice your lands right before this enchantment enters."
    );
    interp!("replaced-entry-is-the-entry-as-modified");
    let mut t = TestGame::new(2);
    t.lands(P0, "Plains", 3);
    let (ids, _) = ugin_puts(&mut t, &["Lotus Vale", "Overlaid Terrain"], &[]);
    assert!(t.on_battlefield(ids[0]), "{}", t.dump_log());
    assert!(t.on_battlefield(ids[1]));
    assert!(t.named_on_battlefield("Plains").is_empty());
    // "If this land would enter, instead sacrifice each other permanent named Sheltered
    // Valley you control, then put this land onto the battlefield."
    let mut t = TestGame::new(2);
    let old = t.battlefield(P0, "Sheltered Valley");
    let (ids, _) = reclaim(&mut t, &["Sheltered Valley", "Sheltered Valley"], &[]);
    assert!(!t.on_battlefield(old));
    assert!(ids.iter().all(|v| t.on_battlefield(*v)), "{}", t.dump_log());
}

#[test]
fn a_permanent_entering_with_a_lotus_vale_sees_it_enter() {
    cr!("603.6a", "614.6");
    interp!("replaced-entry-is-the-entry-as-modified");
    // "Whenever a land you control enters, investigate."
    for cards in [
        ["Lotus Vale", "Tireless Tracker"],
        ["Tireless Tracker", "Lotus Vale"],
    ] {
        let mut t = TestGame::new(2);
        t.lands(P0, "Plains", 2);
        let (ids, _) = ugin_puts(&mut t, &cards, &[]);
        assert!(ids.iter().all(|c| t.on_battlefield(*c)), "{}", t.dump_log());
        assert_eq!(t.named_on_battlefield("Clue Token").len(), 1);
    }
    // The lands were sacrificed before it entered: "Whenever a land you control is put into a
    // graveyard from the battlefield, create a 5/3 green Elemental creature token."
    let mut t = TestGame::new(2);
    t.lands(P0, "Plains", 2);
    let (ids, _) = ugin_puts(&mut t, &["Lotus Vale", "Titania, Protector of Argoth"], &[]);
    assert!(ids.iter().all(|c| t.on_battlefield(*c)), "{}", t.dump_log());
    let tokens = t.g.battlefield.iter().filter(|o| t.g.obj(**o).is_token());
    assert_eq!(tokens.count(), 0, "{}", t.dump_log());
}

#[test]
fn a_land_doesnt_count_a_lotus_vale_entering_with_it() {
    cr!("614.1d", "614.6");
    ruling!(
        "Blackcleave Cliffs",
        "it doesn't take those lands into consideration when determining how many other lands you control."
    );
    ruling!(
        "Deserted Beach",
        "those other lands are not counted when determining if this land enters the battlefield tapped or untapped."
    );
    interp!(
        "replaced-entry-is-the-entry-as-modified",
        "entries-worked-out-before-anything-moves"
    );
    // "This land enters tapped unless you control two or fewer [two or more] other lands." It
    // counts the lands to be sacrificed for Lotus Vale (two) or Heart of Yavimaya (a Forest),
    // which are still there, and not that land.
    for (first, card, forests, tapped) in [
        ("Lotus Vale", "Blackcleave Cliffs", 2, false),
        ("Lotus Vale", "Blackcleave Cliffs", 3, true),
        ("Heart of Yavimaya", "Deserted Beach", 1, true),
        ("Heart of Yavimaya", "Deserted Beach", 2, false),
    ] {
        let mut t = TestGame::new(2);
        t.lands(P0, "Forest", forests);
        let (ids, _) = ugin_puts(&mut t, &[first, card], &[]);
        assert!(ids.iter().all(|c| t.on_battlefield(*c)), "{}", t.dump_log());
        let used = if first == "Lotus Vale" { 2 } else { 1 };
        assert_eq!(t.named_on_battlefield("Forest").len(), forests - used);
        let land = t.g.obj(t.g.current(ids[1]));
        assert_eq!(land.tapped, tapped, "{card} with {forests} Forests");
    }
}

#[test]
fn an_aura_cant_enchant_a_lotus_vale_entering_with_it() {
    cr!("303.4f", "614.6");
    interp!(
        "replaced-entry-is-the-entry-as-modified",
        "entries-worked-out-before-anything-moves"
    );
    // As for the cards Faith's Reward returns: "You can't choose any permanent cards entering
    // at the same time as that Aura." The two Forests sacrificed for Lotus Vale can still be
    // chosen; Wild Growth enchanting one goes to the graveyard, as the land does (CR 704.5m).
    for sacrificed in [false, true] {
        let mut t = TestGame::new(2);
        let forests = t.lands(P0, "Forest", 4);
        for _ in 0..7 {
            t.library_top(P0, "Shock");
        }
        let ugin = t.battlefield(P0, "Ugin, the Spirit Dragon");
        t.g.add_counters(Entity::Object(ugin), "loyalty", 10, None);
        let vale = t.hand(P0, "Lotus Vale");
        let growth = t.hand(P0, "Wild Growth");
        t.activate(P0, ugin, 2, &[]).unwrap();
        t.answer_choose(P0, &[Entity::Object(vale), Entity::Object(growth)]);
        t.answer_choose(
            P0,
            &[Entity::Object(forests[0]), Entity::Object(forests[1])],
        );
        let host = forests[if sacrificed { 1 } else { 2 }];
        t.answer_choose(P0, &[Entity::Object(host)]);
        let from = t.asked().len();
        t.resolve_all();
        assert!(t.on_battlefield(vale), "{}", t.dump_log());
        assert_eq!(offered(&t, from, "Aura will enchant"), [["Forest"; 4]]);
        assert_eq!(t.on_battlefield(growth), !sacrificed, "{}", t.dump_log());
        if sacrificed {
            assert_eq!(t.zone(growth), Zone::Graveyard(P0));
        }
    }
}

#[test]
fn a_power_counting_lands_doesnt_count_a_lotus_vale_entering_with_the_creature_it_modifies() {
    cr!("614.12", "614.6");
    interp!(
        "replaced-entry-is-the-entry-as-modified",
        "entries-worked-out-before-anything-moves"
    );
    // "Each other creature you control enters with a number of additional +1/+1 counters on it
    // equal to this creature's power ...": Master Biomancer, 2/4, equipped with Blackblade
    // Reforged ("Equipped creature gets +1/+1 for each land you control."), with the four
    // Plains, the two to be sacrificed for Lotus Vale among them.
    let mut t = TestGame::new(2);
    t.lands(P0, "Plains", 4);
    let biomancer = t.battlefield(P0, "Master Biomancer");
    let blade = t.battlefield(P0, "Blackblade Reforged");
    t.g.attach(blade, Entity::Object(biomancer));
    t.g.recompute();
    assert_eq!(t.obj_now(biomancer).power(), 6);
    let (ids, _) = ugin_puts(&mut t, &["Lotus Vale", "Grizzly Bears"], &[]);
    assert!(t.on_battlefield(ids[0]), "{}", t.dump_log());
    assert_eq!(t.counters(ids[1], "+1/+1"), 6, "{}", t.dump_log());
    assert_eq!(t.obj_now(biomancer).power(), 5, "two Plains and Lotus Vale");
}

#[test]
fn an_instruction_that_follows_an_entry_may_choose_what_entered_before_it() {
    cr!("614.6");
    ruling!(
        "Land Equilibrium",
        "If an opponent puts a land onto the battlefield under their own control, they may sacrifice that same land."
    );
    // "... instead puts that land onto the battlefield then sacrifices a land of their
    // choice" doesn't modify how another land enters, in whichever order the effects that
    // replace each Lotus Vale's entering are applied.
    for first in [0, 1] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Land Equilibrium");
        t.set_step(P1, Step::PrecombatMain);
        t.graveyard(P1, "Lotus Vale");
        t.graveyard(P1, "Lotus Vale");
        let forests = t.lands(P1, "Forest", 4);
        let plains = t.lands(P1, "Plains", 6);
        let spell = t.hand(P1, "Splendid Reclamation");
        t.cast(P1, spell).go();
        for l in forests {
            t.g.obj_mut(l).tapped = true;
        }
        for l in plains {
            t.g.obj_mut(l).tapped = false;
        }
        // Which Lotus Vale's effects first, then each one's.
        for _ in 0..3 {
            t.answer(P1, DecisionKind::Replacement, Answer::Index(first));
        }
        let from = t.asked().len();
        t.resolve_all();
        // Two lands for each Lotus Vale, and one for Land Equilibrium after each of them.
        let choices = offered(&t, from, "sacrifice");
        assert_eq!(choices.len(), 4, "{choices:?}");
        let vales = choices[3].iter().filter(|n| *n == "Lotus Vale").count();
        assert_eq!(vales, 2, "order {first}: {choices:?}");
    }
}

#[test]
fn mox_diamond_cant_discard_a_land_card_entering_with_it() {
    cr!("614.13a");
    for island in [false, true] {
        let mut t = TestGame::new(2);
        t.answer_yes(P0, true);
        let kept: &[&str] = if island { &["Island"] } else { &[] };
        let (ids, from) = ugin_puts(&mut t, &["Mox Diamond", "Forest"], kept);
        assert!(t.on_battlefield(ids[1]), "{}", t.dump_log());
        assert_eq!(t.on_battlefield(ids[0]), island, "{}", t.dump_log());
        let discard = offered(&t, from, "discard");
        if island {
            assert_eq!(discard, [["Island"]]);
        } else {
            assert!(discard.is_empty(), "{discard:?}");
            assert_eq!(t.zone(ids[0]), Zone::Graveyard(P0));
        }
    }
}

#[test]
fn a_land_card_being_discarded_isnt_discarded_for_a_mox_diamond_entering_instead() {
    cr!("614.13a", "614.6");
    interp!(
        "instead-of-entering-keeps-the-copy",
        "what-moves-with-an-entering-permanent-isnt-used-for-its-entering"
    );
    // A judge forum question (Rules Q&A, "Discarding Twice the Same Card?", July 21, 2015,
    // https://apps.magicjudges.org/forum/topic/19866/), answered by a forum moderator
    // (Callum Milne, Rules NetRep) on August 4, 2015: "No, Norin cannot discard the land for
    // both the Moxodon and the Mind Rot. ... The land has already been chosen to be discarded
    // to Mind Rot, and so cannot also be chosen to be discarded for the Moxodon's ability.
    // Norin will have to discard some other land card if he wants to keep the Moxodon; if
    // Norin does not have another land card he's willing to discard, he's going to be unable
    // to fill the Moxodon's requirement and end up with nothing on the battlefield and both a
    // land and Smiter in the graveyard."
    for island in [false, true] {
        let mut t = TestGame::new(2);
        // An animated Mox Diamond enchanted with Infinite Reflection: "Nontoken creatures you
        // control enter as a copy of enchanted creature."
        let mox = t.battlefield(P0, "Mox Diamond");
        for aura in ["Ensoul Artifact", "Infinite Reflection"] {
            let aura = t.battlefield(P0, aura);
            t.g.attach(aura, Entity::Object(mox));
        }
        // "If a spell or ability an opponent controls causes you to discard this card, put it
        // onto the battlefield instead of putting it into your graveyard."
        let smiter = t.hand(P0, "Loxodon Smiter");
        let forest = t.hand(P0, "Forest");
        let other = island.then(|| t.hand(P0, "Island"));
        t.lands(P1, "Swamp", 3);
        t.set_step(P1, Step::PrecombatMain);
        let rot = t.hand(P1, "Mind Rot");
        t.cast(P1, rot).target(Entity::Player(P0)).go();
        t.answer_choose(P0, &[Entity::Object(smiter), Entity::Object(forest)]);
        let from = t.asked().len();
        t.answer_yes(P0, true);
        t.resolve_all();
        let offers = t.asked()[from..]
            .iter()
            .filter(
                |(_, d)| matches!(d, Decision::YesNo { prompt, .. } if prompt.contains("Discard")),
            )
            .count();
        assert_eq!(offers, island as usize, "{:?}", &t.asked()[from..]);
        assert_eq!(t.g.obj(t.g.current(forest)).zone, Zone::Graveyard(P0));
        let moxes = t.named_on_battlefield("Mox Diamond");
        if let Some(other) = other {
            assert_eq!(moxes.len(), 2, "{}", t.dump_log());
            assert!(moxes.contains(&t.g.current(smiter)));
            assert_eq!(t.g.obj(t.g.current(other)).zone, Zone::Graveyard(P0));
        } else {
            assert_eq!(moxes, [mox], "{}", t.dump_log());
            assert_eq!(t.g.obj(t.g.current(smiter)).zone, Zone::Graveyard(P0));
        }
    }
}

#[test]
fn cards_entering_from_the_hand_arent_discarded_with_it() {
    cr!("614.12a", "614.1c");
    interp!("entering-cards-arent-discarded-with-the-hand");
    // Heightened Awareness ("As this enchantment enters, discard your hand.") put onto the
    // battlefield from the hand.
    let mut t = TestGame::new(2);
    t.lands(P0, "Island", 3);
    let show = t.hand(P0, "Show and Tell");
    let awareness = t.hand(P0, "Heightened Awareness");
    let shock = t.hand(P0, "Shock");
    t.cast(P0, show).go();
    t.answer_choose(P0, &[Entity::Object(awareness)]);
    t.resolve_all();
    assert!(t.on_battlefield(awareness), "{}", t.dump_log());
    assert_eq!(t.zone(shock), Zone::Graveyard(P0));
    // Nor is a card entering with it.
    for cards in [
        ["Heightened Awareness", "Forest"],
        ["Forest", "Heightened Awareness"],
    ] {
        let mut t = TestGame::new(2);
        let (ids, _) = ugin_puts(&mut t, &cards, &["Grizzly Bears"]);
        assert!(ids.iter().all(|c| t.on_battlefield(*c)), "{}", t.dump_log());
        assert_eq!(t.hand_size(P0), 0);
        assert!(t.in_graveyard(P0, "Grizzly Bears"));
        assert!(t.in_graveyard(P0, "Shock"));
    }
}

#[test]
fn a_permanent_its_own_effect_puts_into_the_graveyard_is_exiled_by_rest_in_peace() {
    cr!("614.6", "616.1f", "616.2");
    interp!("replaced-entry-is-the-entry-as-modified");
    // "If you don't, put it into its owner's graveyard." is what the entering becomes, so
    // Rest in Peace's "If a card or token would be put into a graveyard from anywhere, exile
    // it instead." then applies to it; with nothing sacrificed or discarded, alone or
    // entering with another permanent.
    for (card, others) in [
        ("Mox Diamond", &["Grizzly Bears"][..]),
        ("Mox Diamond", &[]),
        ("Lotus Vale", &["Grizzly Bears"]),
        ("Lotus Vale", &[]),
    ] {
        for rest_in_peace in [true, false] {
            let mut t = TestGame::new(2);
            if rest_in_peace {
                t.battlefield(P1, "Rest in Peace");
            }
            t.answer_yes(P0, false);
            let cards = [&[card], others].concat();
            let (ids, _) = ugin_puts(&mut t, &cards, &["Forest"]);
            let expected = if rest_in_peace {
                Zone::Exile
            } else {
                Zone::Graveyard(P0)
            };
            assert_eq!(t.zone(ids[0]), expected, "{card}: {}", t.dump_log());
            assert!(ids[1..].iter().all(|o| t.on_battlefield(*o)), "{card}");
            assert!(t.in_hand(P0, "Forest"), "{card}");
        }
    }
}
