//! CR 603.10, 603.10a: a leaves-the-battlefield ability looks back in time, at "the
//! appearance of objects immediately prior to the event". A creature that leaves the
//! battlefield together with the Aura or Equipment attached to it was enchanted or equipped,
//! whichever of them is moved first (the order its owner puts them into the graveyard in, or
//! the order they entered in); and a creature that was blocking another as it died was
//! blocking it, whether the creature it blocked stays on the battlefield or dies with it.

use mtg_engine::card::card;
use mtg_engine::decision::*;
use mtg_engine::object::FaceState;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

fn supported(name: &str) {
    let c = card(name);
    assert!(
        c.is_fully_supported(),
        "{name}: unsupported {:?}",
        c.unsupported_text()
    );
}

#[test]
fn a_creature_destroyed_with_its_equipment_died_equipped() {
    cr!("603.10", "603.10a");
    for name in [
        "Stone Haven Outfitter",
        "Bonesplitter",
        "Grizzly Bears",
        "Akroma's Vengeance",
    ] {
        supported(name);
    }
    // Bonesplitter entered before the Bears (as an Equipment cast first does) or after them.
    for equipment_first in [true, false] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Stone Haven Outfitter");
        let (plate, bears) = if equipment_first {
            let plate = t.battlefield(P0, "Bonesplitter");
            (plate, t.battlefield(P0, "Grizzly Bears"))
        } else {
            let bears = t.battlefield(P0, "Grizzly Bears");
            (t.battlefield(P0, "Bonesplitter"), bears)
        };
        t.lands(P0, "Plains", 1);
        t.activate(P0, plate, 0, &[Entity::Object(bears)]).unwrap();
        t.resolve();
        assert_eq!(t.obj_now(plate).attached_to, Some(Entity::Object(bears)));
        // "Destroy all artifacts, creatures, and enchantments.": the Outfitter, Bonesplitter
        // and the Bears are destroyed at the same time. The Outfitter's "Whenever an
        // equipped creature you control dies, draw a card." looks back in time: the Bears
        // died equipped.
        t.lands(P0, "Plains", 6);
        let vengeance = t.hand(P0, "Akroma's Vengeance");
        let library = t.library_size(P0);
        t.cast(P0, vengeance).go();
        t.resolve_all();
        assert!(!t.on_battlefield(bears) && !t.on_battlefield(plate));
        assert_eq!(
            library - t.library_size(P0),
            1,
            "the Equipment entered first: {equipment_first}"
        );
    }
}

#[test]
fn an_aura_put_into_the_graveyard_before_its_creature_still_enchanted_it() {
    cr!("603.10", "603.10a", "404.3");
    ruling!(
        "Hateful Eidolon",
        "If an Aura you control is destroyed at the same time as the creature it enchants, Hateful Eidolon's triggered ability counts that Aura to determine whether it triggers and how many cards you'll draw."
    );
    supported("Hateful Eidolon");
    supported("Holy Strength");
    // P0 puts the three cards into their graveyard in either order: the Aura before or
    // after the Bears (CR 404.3: the owner arranges them).
    for (order, aura_first) in [(vec![2, 0, 1], true), (vec![0, 1, 2], false)] {
        let mut t = TestGame::new(2);
        let eidolon = t.battlefield(P0, "Hateful Eidolon");
        let bears = t.battlefield(P0, "Grizzly Bears");
        t.lands(P0, "Plains", 7);
        let strength = t.hand(P0, "Holy Strength");
        let strength = t.cast(P0, strength).target(bears).go();
        t.resolve();
        let strength = t.g.current(strength);
        assert_eq!(t.pt(bears), (3, 4));
        let vengeance = t.hand(P0, "Akroma's Vengeance");
        t.answer(P0, DecisionKind::Order, Answer::Indices(order.clone()));
        let library = t.library_size(P0);
        t.cast(P0, vengeance).go();
        t.resolve_all();
        let asked: Vec<Vec<String>> = t
            .asked()
            .into_iter()
            .filter_map(|(_, d)| match d {
                Decision::Order { items, .. } => Some(items),
                _ => None,
            })
            .collect();
        let names = |ids: &[ObjectId]| ids.iter().map(|i| t.g.describe(*i)).collect::<Vec<_>>();
        assert_eq!(asked, vec![names(&[eidolon, bears, strength])]);
        assert!(!t.on_battlefield(bears));
        // One trigger, for the Bears (the Eidolon wasn't enchanted): one card for Holy
        // Strength.
        assert_eq!(
            library - t.library_size(P0),
            1,
            "the Aura put into the graveyard first: {aura_first}"
        );
    }
}

/// Baneblade Scoundrel // Baneclaw Marauder on the battlefield with its back face up (a 5/4
/// with "Whenever this creature becomes blocked, each creature blocking it gets -1/-1 until
/// end of turn." and "Whenever a creature blocking this creature dies, that creature's
/// controller loses 1 life.").
fn marauder(t: &mut TestGame, p: PlayerId) -> ObjectId {
    let id = t.battlefield(p, "Baneblade Scoundrel // Baneclaw Marauder");
    let o = &mut t.g.objects[id.0 as usize];
    o.face = FaceState::Back;
    o.base = o
        .card
        .clone()
        .expect("a card")
        .characteristics(FaceState::Back);
    t.g.recompute();
    assert_eq!(t.g.obj(id).chars.name.as_str(), "Baneclaw Marauder");
    id
}

#[test]
fn a_creature_blocking_baneclaw_marauder_was_blocking_it_as_it_died() {
    cr!("603.10", "603.10a");
    supported("Baneblade Scoundrel // Baneclaw Marauder");
    // Grizzly Bears block it and die (1/1 after its -1/-1, dealt 5): the Marauder stays.
    let mut t = TestGame::new(2);
    let m = marauder(&mut t, P0);
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.set_step(P0, Step::BeginningOfCombat);
    let life = t.life(P1);
    t.attack(&[(m, Entity::Player(P1))], &[(bears, m)]);
    t.resolve_all();
    assert!(t.on_battlefield(m));
    assert!(!t.on_battlefield(bears));
    assert_eq!(life - t.life(P1), 1, "P1's blocker died");
}

#[test]
fn creatures_blocking_baneclaw_marauder_that_die_with_it_were_blocking_it() {
    cr!("603.10", "603.10a", "404.3");
    supported("Act of Treason");
    // P1's Marauder, stolen by P0 with Act of Treason, attacks P1 and is blocked by two of
    // P1's Hill Giants (2/2 after its -1/-1): all three die at the same time and go to P1's
    // graveyard, in the order P1 chooses (CR 404.3). Each Giant was blocking it, whether
    // the Giants or the Marauder are put there first.
    for (order, giants_first) in [(vec![1, 2, 0], true), (vec![0, 1, 2], false)] {
        let mut t = TestGame::new(2);
        let m = marauder(&mut t, P1);
        let giants = [
            t.battlefield(P1, "Hill Giant"),
            t.battlefield(P1, "Hill Giant"),
        ];
        t.lands(P0, "Mountain", 3);
        let treason = t.hand(P0, "Act of Treason");
        t.cast(P0, treason).target(m).go();
        t.resolve();
        assert_eq!(t.obj_now(m).controller, P0);
        t.answer(P1, DecisionKind::Order, Answer::Indices(order.clone()));
        let life = t.life(P1);
        t.attack(
            &[(m, Entity::Player(P1))],
            &[(giants[0], m), (giants[1], m)],
        );
        t.resolve_all();
        let asked: Vec<Vec<String>> = t
            .asked()
            .into_iter()
            .filter_map(|(p, d)| match d {
                Decision::Order { items, .. } if p == P1 => Some(items),
                _ => None,
            })
            .collect();
        let names = |ids: &[ObjectId]| ids.iter().map(|i| t.g.describe(*i)).collect::<Vec<_>>();
        assert_eq!(asked, vec![names(&[m, giants[0], giants[1]])]);
        assert!(!t.on_battlefield(m));
        assert!(giants.iter().all(|g| !t.on_battlefield(*g)));
        assert_eq!(
            life - t.life(P1),
            2,
            "the Giants put there first: {giants_first}"
        );
    }
}

#[test]
fn kraven_compares_a_dying_creature_with_the_creatures_dying_with_it() {
    cr!("603.10", "603.10a");
    // Kraven the Hunter: "Whenever a creature an opponent controls with the greatest power
    // among creatures that player controls dies, draw a card and put a +1/+1 counter on
    // Kraven the Hunter." P1's Hill Giant (3 power) and Grizzly Bears (2) die at once and
    // Llanowar Elves (1) stays: immediately before the event only the Giant had the
    // greatest power among P1's creatures, so the ability triggers once, not also for the
    // Bears, whose power is the greatest among the creatures P1 has left.
    supported("Kraven the Hunter");
    let mut t = TestGame::new(2);
    let kraven = t.battlefield(P0, "Kraven the Hunter");
    let giant = t.battlefield(P1, "Hill Giant");
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.battlefield(P1, "Llanowar Elves");
    let hand = t.hand_size(P0);
    t.g.destroy_all(vec![giant, bears], None, false);
    t.settle();
    assert_eq!(t.stack_len(), 1, "{}", t.dump_log());
    t.resolve_all();
    assert_eq!(t.hand_size(P0), hand + 1);
    assert_eq!(t.counters(kraven, "+1/+1"), 1);
}
