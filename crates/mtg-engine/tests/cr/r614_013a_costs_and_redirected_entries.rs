//! CR 614.13a (reworded by the CR effective 2026-11-06): "You can’t choose the object that
//! will become that permanent or any other object entering or leaving any zone at the same
//! time that object is entering." That goes for the costs "as this enters" effects have a
//! player pay, and for a permanent entering only because a replacement effect put it onto
//! the battlefield instead of where the rest of its event goes (work item
//! engine-fixes-dec23).

use mtg_engine::ability::LibraryPosition;
use mtg_engine::card::card;
use mtg_engine::decision::Decision;
use mtg_engine::events::MoveCause;
use mtg_engine::object::*;
use mtg_engine::replacement::{EtbInfo, MoveEv};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

fn supported(name: &str) {
    let c = card(name);
    assert!(
        c.is_fully_supported(),
        "{name}: unsupported {:?}",
        c.unsupported_text()
    );
}

fn move_to(obj: ObjectId, to: Zone, p: PlayerId) -> MoveEv {
    MoveEv {
        obj,
        to,
        pos: LibraryPosition::Top,
        cause: MoveCause::Effect,
        by: Some(p),
        etb: EtbInfo {
            controller: (to == Zone::Battlefield).then_some(p),
            ..Default::default()
        },
        source: None,
    }
}

fn graveyard(t: &TestGame, p: PlayerId) -> Vec<String> {
    t.g.player(p)
        .graveyard
        .iter()
        .map(|c| t.g.obj(*c).chars.name.to_string())
        .collect()
}

/// The candidates of each choice of objects P0 was asked for.
fn candidates(t: &TestGame) -> Vec<Vec<Entity>> {
    t.asked()
        .iter()
        .filter_map(|(p, d)| match d {
            Decision::ChooseEntities { candidates, .. } if *p == P0 => Some(candidates.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn a_permanent_leaving_as_it_enters_cant_be_returned_for_rescuer_sphinx() {
    cr!("614.13a", "614.12a");
    ruling!(
        "Rescuer Sphinx",
        "If Rescuer Sphinx somehow enters the battlefield at the same time as another permanent, you can’t return that permanent. You may choose only permanents that are already on the battlefield."
    );
    supported("Rescuer Sphinx");
    // "As this creature enters, you may return a nonland permanent you control to its
    // owner's hand. If you do, this creature enters with a +1/+1 counter on it."
    let mut t = TestGame::new(2);
    let sphinx = t.hand(P0, "Rescuer Sphinx");
    let entering = t.hand(P0, "Bottle Gnomes");
    let leaving = t.battlefield(P0, "Memnite");
    let staying = t.battlefield(P0, "Ornithopter");
    let third = t.battlefield(P0, "Grizzly Bears");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[Entity::Object(staying)]);
    t.g.move_objects(vec![
        move_to(sphinx, Zone::Battlefield, P0),
        move_to(leaving, Zone::Graveyard(P0), P0),
        move_to(entering, Zone::Battlefield, P0),
    ]);
    let mut asked = candidates(&t);
    asked[0].sort();
    assert_eq!(
        asked,
        vec![vec![Entity::Object(staying), Entity::Object(third)]],
        "{}",
        t.dump_log()
    );
    assert!(!t.on_battlefield(staying));
    let sphinx = t.named_on_battlefield("Rescuer Sphinx")[0];
    assert_eq!(t.counters(sphinx, "+1/+1"), 1);

    // With nothing but the permanent leaving, the cost can't be paid: it isn't offered.
    let mut t = TestGame::new(2);
    let sphinx = t.hand(P0, "Rescuer Sphinx");
    let leaving = t.battlefield(P0, "Memnite");
    t.answer_yes(P0, true);
    t.g.move_objects(vec![
        move_to(sphinx, Zone::Battlefield, P0),
        move_to(leaving, Zone::Graveyard(P0), P0),
    ]);
    let sphinx = t.named_on_battlefield("Rescuer Sphinx")[0];
    assert_eq!(t.counters(sphinx, "+1/+1"), 0, "{}", t.dump_log());
    assert_eq!(graveyard(&t, P0), vec!["Memnite"]);
}

#[test]
fn a_land_card_entering_with_mox_diamond_cant_be_discarded_for_it() {
    cr!("614.13a", "614.1a");
    supported("Mox Diamond");
    // "If this artifact would enter, you may discard a land card instead. If you do, put this
    // artifact onto the battlefield. If you don't, put it into its owner's graveyard."
    let mut t = TestGame::new(2);
    let mox = t.hand(P0, "Mox Diamond");
    let forest = t.hand(P0, "Forest");
    t.answer_yes(P0, true);
    t.g.move_objects(vec![
        move_to(mox, Zone::Battlefield, P0),
        move_to(forest, Zone::Battlefield, P0),
    ]);
    assert_eq!(
        t.named_on_battlefield("Forest").len(),
        1,
        "{}",
        t.dump_log()
    );
    assert!(t.named_on_battlefield("Mox Diamond").is_empty());
    assert_eq!(graveyard(&t, P0), vec!["Mox Diamond"]);
}

#[test]
fn grifters_blade_may_choose_a_creature_leaving_as_it_enters() {
    // Choosing the creature it enters attached to moves nothing: only the entering objects
    // are kept out of it.
    cr!("614.13a", "301.5e");
    interp!("as-enters-choices-that-move-nothing-may-take-leaving-objects");
    ruling!(
        "Grifter's Blade",
        "If you don't control a creature Grifter's Blade could be attached to, it simply enters unattached."
    );
    supported("Grifter's Blade");
    let mut t = TestGame::new(2);
    let blade = t.hand(P0, "Grifter's Blade");
    let entering = t.hand(P0, "Bottle Gnomes");
    let leaving = t.battlefield(P0, "Memnite");
    let staying = t.battlefield(P0, "Grizzly Bears");
    t.answer_choose(P0, &[Entity::Object(leaving)]);
    t.g.move_objects(vec![
        move_to(leaving, Zone::Graveyard(P0), P0),
        move_to(blade, Zone::Battlefield, P0),
        move_to(entering, Zone::Battlefield, P0),
    ]);
    let mut asked = candidates(&t);
    asked[0].sort();
    assert_eq!(
        asked,
        vec![vec![Entity::Object(leaving), Entity::Object(staying)]],
        "{}",
        t.dump_log()
    );
    t.settle();
    // The creature has left: the Blade is on the battlefield unattached.
    let blade = t.named_on_battlefield("Grifter's Blade")[0];
    assert_eq!(t.obj_now(blade).attached_to, None);
}

#[test]
fn a_card_discarded_with_one_that_enters_instead_cant_be_chosen_as_it_enters() {
    // Loxodon Smiter's ability ("If a spell or ability an opponent controls causes you to
    // discard this card, put it onto the battlefield instead of putting it into your
    // graveyard.") on a creature with a cost to pay as it enters. No card has both.
    cr!("614.13a", "614.6");
    supported("Mind Rot");
    let hound = |t: &mut TestGame| {
        let c = crate::r506_common::custom_card(
            "Hoarding Hound",
            "Creature — Dog",
            Some((2, 2)),
            "As this creature enters, you may discard a card. If you do, this creature enters with a +1/+1 counter on it.\nIf a spell or ability an opponent controls causes you to discard this card, put it onto the battlefield instead of putting it into your graveyard.",
        );
        assert!(c.is_fully_supported(), "{:?}", c.unsupported_text());
        t.custom(P0, c, Zone::Hand(P0))
    };
    for third in [true, false] {
        let mut t = TestGame::new(2);
        t.set_step(P1, Step::PrecombatMain);
        let hound = hound(&mut t);
        let bears = t.hand(P0, "Grizzly Bears");
        let elves = third.then(|| t.hand(P0, "Llanowar Elves"));
        // Mind Rot: "Target player discards two cards."
        let rot = t.hand(P1, "Mind Rot");
        t.lands(P1, "Swamp", 3);
        if third {
            t.answer_choose(P0, &[Entity::Object(hound), Entity::Object(bears)]);
        }
        t.answer_yes(P0, true);
        t.cast(P1, rot).target(P0).go();
        let from = candidates(&t).len();
        t.resolve();
        let entered = t.named_on_battlefield("Hoarding Hound");
        assert_eq!(entered.len(), 1, "{}", t.dump_log());
        assert_eq!(
            t.counters(entered[0], "+1/+1"),
            third as u32,
            "{}",
            t.dump_log()
        );
        assert_eq!(t.hand_size(P0), 0);
        if let Some(elves) = elves {
            let asked = candidates(&t);
            // Any choice made after choosing what to discard is among the Elves alone.
            for c in &asked[from + 1..] {
                assert_eq!(*c, vec![Entity::Object(elves)]);
            }
        }
    }
}

#[test]
fn a_copy_may_be_of_a_creature_leaving_as_it_enters() {
    // Copying a creature doesn't move it either, whether the permanent enters as a copy (Clone)
    // or becomes one as it enters (Cursed Mirror).
    cr!("614.13a", "614.12a");
    interp!("as-enters-choices-that-move-nothing-may-take-leaving-objects");
    ruling!(
        "Clone",
        "If Clone somehow enters at the same time as another creature, Clone can't become a copy of that creature. You may choose only a creature that's already on the battlefield."
    );
    ruling!(
        "Cursed Mirror",
        "If Cursed Mirror somehow enters the battlefield at the same time as a creature, it can't become a copy of that creature. You may choose only a creature that's already on the battlefield."
    );
    for name in ["Clone", "Cursed Mirror"] {
        supported(name);
        let mut t = TestGame::new(2);
        let copier = t.hand(P0, name);
        let entering = t.hand(P0, "Bottle Gnomes");
        let leaving = t.battlefield(P0, "Hill Giant");
        let staying = t.battlefield(P0, "Grizzly Bears");
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[Entity::Object(leaving)]);
        t.g.move_objects(vec![
            move_to(leaving, Zone::Graveyard(P0), P0),
            move_to(copier, Zone::Battlefield, P0),
            move_to(entering, Zone::Battlefield, P0),
        ]);
        let mut asked = candidates(&t);
        asked[0].sort();
        assert_eq!(
            asked,
            vec![vec![Entity::Object(leaving), Entity::Object(staying)]],
            "{name}: {}",
            t.dump_log()
        );
        assert_eq!(graveyard(&t, P0), vec!["Hill Giant"]);
        t.g.recompute();
        let copy = t.named_on_battlefield("Hill Giant");
        assert_eq!(copy.len(), 1, "{name}: {}", t.dump_log());
        assert_eq!(t.g.current(copier), copy[0]);
    }
}

#[test]
fn sin_may_remove_the_counters_of_a_creature_leaving_as_it_enters() {
    // "As Sin enters, remove all counters from any number of artifacts, creatures, and
    // enchantments. Sin enters with X +1/+1 counters on it, where X is twice the number of
    // counters removed this way." moves none of them, so an object leaving may be chosen.
    cr!("614.13a", "614.1c", "614.12a");
    interp!("as-enters-choices-that-move-nothing-may-take-leaving-objects");
    supported("Sin, Unending Cataclysm");
    let mut t = TestGame::new(2);
    let sin = t.hand(P0, "Sin, Unending Cataclysm");
    let entering = t.hand(P0, "Bottle Gnomes");
    let leaving = t.battlefield(P1, "Hill Giant");
    let staying = t.battlefield(P0, "Grizzly Bears");
    for (o, n) in [(leaving, 2), (staying, 1)] {
        t.g.obj_mut(o).counters.insert("+1/+1".into(), n);
    }
    t.g.recompute();
    t.answer_choose(P0, &[Entity::Object(leaving)]);
    t.g.move_objects(vec![
        move_to(leaving, Zone::Hand(P1), P1),
        move_to(sin, Zone::Battlefield, P0),
        move_to(entering, Zone::Battlefield, P0),
    ]);
    let mut asked = candidates(&t);
    asked[0].sort();
    assert_eq!(
        asked,
        vec![vec![Entity::Object(leaving), Entity::Object(staying)]],
        "{}",
        t.dump_log()
    );
    let sin = t.g.current(sin);
    assert_eq!(t.counters(sin, "+1/+1"), 4, "{}", t.dump_log());
    assert_eq!(t.counters(staying, "+1/+1"), 1);
    assert!(t.in_hand(P1, "Hill Giant"));
}

/// A permanent whose entering has its controller choose objects that change zones.
struct Taker {
    name: &'static str,
    /// A card it can take, and the zone it takes it from.
    takes: &'static str,
    from: Zone,
    /// How many it takes, or 0 for any number.
    n: usize,
    /// X, for a spell cast with one.
    x: Option<i32>,
    /// Without them it's put into its owner's graveyard instead of entering.
    needs_them: bool,
}

/// `taker` enters with one object it could take entering and another leaving the zone it takes
/// them from, and `staying` more that stay there. Returns whether it entered.
fn enter_taking(k: &Taker, staying: usize) -> bool {
    let what = format!("{} with {staying} {} staying", k.name, k.takes);
    let mut t = TestGame::new(2);
    // Cards in exile are P1's (Ulamog's Despoiler: "cards your opponents own from exile").
    let owner = if k.from == Zone::Exile { P1 } else { P0 };
    // Not where it would go if it were taken.
    let out = match k.from {
        Zone::Hand(_) => Zone::Exile,
        _ => Zone::Hand(owner),
    };
    let taker = t.hand(P0, k.name);
    // (Living Lore's instant can't enter.)
    let enters = k.takes != "Shock";
    let mut others: Vec<ObjectId> = (0..staying + 1 + usize::from(enters))
        .map(|_| t.place_def(owner, card(k.takes), k.from))
        .collect();
    let leaving = others.remove(0);
    let entering = enters.then(|| others.remove(0));
    let mut enter = move_to(taker, Zone::Battlefield, P0);
    enter.etb.cast = k.x.map(|x| CastInfo {
        x: Some(x),
        was_cast: true,
        ..Default::default()
    });
    let mut moves = vec![move_to(leaving, out, owner), enter];
    if let Some(o) = entering {
        moves.push(move_to(o, Zone::Battlefield, P0));
    }
    t.answer_yes(P0, true);
    t.g.move_objects(moves);
    let staying: Vec<Entity> = others.iter().map(|o| Entity::Object(*o)).collect();
    let asked = candidates(&t);
    // The first choice is of what it takes; with any number to take, or more than it takes,
    // there's one.
    if staying.len() > k.n {
        assert!(!asked.is_empty(), "{what}: {}", t.dump_log());
    }
    if let Some(first) = asked.first() {
        let mut first = first.clone();
        first.sort();
        assert_eq!(first, staying, "{what}: {}", t.dump_log());
    }
    assert_eq!(
        t.zone(t.g.current(leaving)),
        out,
        "{what}: {}",
        t.dump_log()
    );
    if let Some(o) = entering {
        let at = t.g.current(o);
        assert!(t.on_battlefield(at), "{what}: {}", t.dump_log());
    }
    t.on_battlefield(t.g.current(taker))
}

#[test]
fn no_object_entering_or_leaving_with_a_permanent_is_taken_as_it_enters() {
    cr!("614.13a", "614.1a", "614.1c");
    ruling!(
        "Devouring Hellion",
        "If Devouring Hellion somehow enters the battlefield at the same time as another creature or planeswalker, you can’t sacrifice that creature or planeswalker."
    );
    ruling!(
        "Shimatsu the Bloodcloaked",
        "you can't sacrifice any creatures that enter at the same time it does"
    );
    interp!("as-enters-choices-that-move-nothing-may-take-leaving-objects");
    let taker = |name, takes, from, n| Taker {
        name,
        takes,
        from,
        n,
        x: None,
        needs_them: false,
    };
    let field = |name, takes, n| taker(name, takes, Zone::Battlefield, n);
    let land = |name, takes, n| Taker {
        needs_them: true,
        ..field(name, takes, n)
    };
    let grave = |name, takes, n| taker(name, takes, Zone::Graveyard(P0), n);
    let takers = [
        // "As this creature enters, (you may) sacrifice any number of ..."
        field("Devouring Hellion", "Grizzly Bears", 0),
        field("Dracoplasm", "Grizzly Bears", 0),
        field("Shimatsu the Bloodcloaked", "Grizzly Bears", 0),
        field("Thunder-Thrash Elder", "Grizzly Bears", 0),
        field("Famished Worldsire", "Forest", 0),
        field("Wood Elemental", "Forest", 0),
        // "If this land would enter, sacrifice ... instead. If you do, put this land onto the
        // battlefield. If you don't, put it into its owner's graveyard."
        land("Lotus Vale", "Forest", 2),
        land("Scorched Ruins", "Forest", 2),
        land("Balduvian Trading Post", "Mountain", 1),
        land("Heart of Yavimaya", "Forest", 1),
        land("Kjeldoran Outpost", "Plains", 1),
        land("Lake of the Dead", "Swamp", 1),
        land("Soldevi Excavations", "Island", 1),
        // "..., you may discard a land card instead."
        Taker {
            from: Zone::Hand(P0),
            ..land("Mox Diamond", "Forest", 1)
        },
        // "As Indominus Rex enters, discard any number of creature cards."
        taker("Indominus Rex, Alpha", "Grizzly Bears", Zone::Hand(P0), 0),
        // "As this ... enters, (you may) exile ... from your graveyard" / "from graveyards".
        grave("Living Lore", "Shock", 1),
        grave("Sutured Ghoul", "Grizzly Bears", 0),
        grave("Dermotaxi", "Grizzly Bears", 1),
        grave("The Mimeoplasm", "Grizzly Bears", 2),
        Taker {
            x: Some(2),
            ..grave("Mimeoplasm, Revered One", "Grizzly Bears", 0)
        },
        Taker {
            x: Some(2),
            needs_them: true,
            ..grave("Frankenstein's Monster", "Grizzly Bears", 2)
        },
        // "As this creature enters, you may put two cards your opponents own from exile into
        // their owners' graveyards."
        taker("Ulamog's Despoiler", "Grizzly Bears", Zone::Exile, 2),
    ];
    for k in &takers {
        supported(k.name);
        assert!(enter_taking(k, k.n + 1), "{}", k.name);
        if k.n > 0 {
            // One too few: the two others don't count.
            assert_eq!(enter_taking(k, k.n - 1), !k.needs_them, "{}", k.name);
        }
    }
}

/// "As this creature enters, you may [cost]. If you do, this creature enters with a +1/+1
/// counter on it.", put onto the battlefield by P0 with an Ornithopter as a Memnite leaves
/// `zone`, where the cost's objects are (with `staying`, Grizzly Bears too). Returns whether the
/// cost was offered, the objects offered for it by name, and how many +1/+1 counters the creature
/// has.
fn enter_paying(cost: &str, zone: Zone, staying: bool) -> (bool, Vec<Vec<String>>, u32) {
    let text = format!(
        "As this creature enters, you may {cost}. If you do, this creature enters with a +1/+1 counter on it."
    );
    let hound =
        crate::r506_common::custom_card("Hoarding Hound", "Creature — Dog", Some((2, 2)), &text);
    let mut t = TestGame::new(2);
    let from = match zone {
        Zone::Battlefield => Zone::Hand(P0),
        z => z,
    };
    let hound = t.custom(P0, hound, from);
    let entering = t.place_def(P0, card("Ornithopter"), from);
    let leaving = t.place_def(P0, card("Memnite"), zone);
    if staying {
        t.place_def(P0, card("Grizzly Bears"), zone);
    }
    t.settle();
    t.answer_yes(P0, true);
    t.g.move_objects(vec![
        move_to(leaving, Zone::Exile, P0),
        move_to(hound, Zone::Battlefield, P0),
        move_to(entering, Zone::Battlefield, P0),
    ]);
    assert!(t.on_battlefield(t.g.current(entering)), "{cost}");
    assert!(t.in_exile("Memnite"), "{cost}: {}", t.dump_log());
    let offered = |(p, d): &(PlayerId, Decision)| *p == P0 && matches!(d, Decision::YesNo { .. });
    let names = |c: &Vec<Entity>| {
        let name = |e: &Entity| t.g.obj(e.object().unwrap()).chars.name.to_string();
        let mut names: Vec<String> = c.iter().map(name).collect();
        names.sort();
        names
    };
    (
        t.asked().iter().any(offered),
        candidates(&t).iter().map(names).collect(),
        t.counters(t.g.current(hound), "+1/+1"),
    )
}

#[test]
fn the_cost_of_entering_takes_nothing_entering_or_leaving_with_it() {
    // The costs that move objects (cards have few of them: Rescuer Sphinx returns a permanent).
    cr!("614.13a", "614.12a", "118.3");
    interp!("as-enters-choices-that-move-nothing-may-take-leaving-objects");
    let (hand, graveyard) = (Zone::Hand(P0), Zone::Graveyard(P0));
    for (cost, zone) in [
        ("sacrifice a creature", Zone::Battlefield),
        (
            "return a creature you control to its owner's hand",
            Zone::Battlefield,
        ),
        ("discard a card", hand),
        (
            "put a card from your hand on the bottom of your library",
            hand,
        ),
        ("exile a creature card from your graveyard", graveyard),
        (
            "sacrifice one or more creatures with total power 1 or greater",
            Zone::Battlefield,
        ),
        (
            "exile one or more creature cards from your graveyard with total power 1 or greater",
            graveyard,
        ),
    ] {
        assert_eq!(
            enter_paying(cost, zone, false),
            (false, vec![], 0),
            "{cost}"
        );
        let (offered, objects, counters) = enter_paying(cost, zone, true);
        assert!(offered, "{cost}");
        for o in objects {
            assert_eq!(o, ["Grizzly Bears"], "{cost}");
        }
        assert_eq!(counters, 1, "{cost}");
    }
}

#[test]
fn the_cost_of_entering_may_tap_a_creature_leaving_as_it_enters() {
    // Tapping it moves nothing.
    cr!("614.13a", "614.12a", "118.3");
    interp!("as-enters-choices-that-move-nothing-may-take-leaving-objects");
    let cost = "tap an untapped creature you control";
    let paid = enter_paying(cost, Zone::Battlefield, false);
    assert_eq!((paid.0, paid.2), (true, 1));
    let (_, objects, counters) = enter_paying(cost, Zone::Battlefield, true);
    assert_eq!(objects, [["Grizzly Bears", "Memnite"]]);
    assert_eq!(counters, 1);
}
