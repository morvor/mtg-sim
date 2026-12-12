//! CR 603.10, 603.10a, 603.4: whether an ability that looks back in time triggers is
//! determined from the game immediately before its trigger event, the check of its
//! intervening "if" included: a condition about the permanents on the battlefield sees
//! those that left in the event (`lookback-intervening-if-sees-the-board-before`). The
//! condition is checked again, against the game as it is then, as the ability resolves.

use mtg_engine::card::card;
use mtg_engine::testing::*;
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
fn attendant_of_vraska_dying_with_vraska_triggers_and_does_nothing() {
    cr!("603.10", "603.10a", "603.4");
    interp!("lookback-intervening-if-sees-the-board-before");
    ruling!(
        "Attendant of Vraska",
        "If you don’t control a Vraska planeswalker as Attendant of Vraska’s triggered ability resolves, possibly because Vraska left the battlefield at the same time as Attendant of Vraska, you won’t gain life."
    );
    for name in [
        "Attendant of Vraska",
        "Vraska, Golgari Queen",
        "Planar Cleansing",
    ] {
        supported(name);
    }
    // "When this creature dies, if you control a Vraska planeswalker, you gain life equal
    // to this creature's power." Planar Cleansing destroys the Attendant and Vraska at
    // once. P0 controlled a Vraska planeswalker immediately before, so the ability
    // triggers; as it resolves P0 controls none, and it does nothing (the ruling). With a
    // Vraska put onto the battlefield while the ability waits, P0 controls one as it
    // resolves and gains 3 life, the Attendant's power as it last existed.
    for vraska_in_response in [false, true] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Vraska, Golgari Queen");
        t.battlefield(P0, "Attendant of Vraska");
        t.lands(P0, "Plains", 6);
        let cleansing = t.hand(P0, "Planar Cleansing");
        t.cast(P0, cleansing).go();
        t.resolve();
        assert!(t.in_graveyard(P0, "Attendant of Vraska"));
        assert!(t.in_graveyard(P0, "Vraska, Golgari Queen"));
        assert_eq!(t.stack_len(), 1, "{}", t.dump_log());
        if vraska_in_response {
            t.battlefield(P0, "Vraska, Golgari Queen");
        }
        t.resolve_all();
        let gained = if vraska_in_response { 3 } else { 0 };
        assert_eq!(t.life(P0), 20 + gained, "{}", t.dump_log());
    }
}

#[test]
fn drizzt_compares_a_dying_elesh_norns_power_with_his_own_before_she_left() {
    cr!("603.10", "603.10a", "603.4");
    interp!("lookback-intervening-if-sees-the-board-before");
    ruling!(
        "Drizzt Do'Urden",
        "Drizzt's last ability checks his power both at the time the creature dies and at the time the ability resolves."
    );
    for name in ["Drizzt Do'Urden", "Elesh Norn, Grand Cenobite", "Murder"] {
        supported(name);
    }
    // "Whenever a creature dies, if it had power greater than Drizzt's power, put a number
    // of +1/+1 counters on Drizzt equal to the difference." Elesh Norn (4/7, "Other
    // creatures you control get +2/+2") makes Drizzt 5/5. She dies: immediately before
    // the event her power, 4, isn't greater than Drizzt's, 5 (603.10: "the appearance of
    // objects immediately prior to the event"), so the ability doesn't trigger, although
    // Drizzt is 3/3 once she has left.
    let mut t = TestGame::new(2);
    let d = t.battlefield(P0, "Drizzt Do'Urden");
    let norn = t.battlefield(P0, "Elesh Norn, Grand Cenobite");
    assert_eq!(t.pt(d).0, 5);
    t.lands(P0, "Swamp", 3);
    let murder = t.hand(P0, "Murder");
    t.cast(P0, murder).target(norn).go();
    t.resolve();
    assert!(t.in_graveyard(P0, "Elesh Norn, Grand Cenobite"));
    assert_eq!(t.stack_len(), 0, "{}", t.dump_log());
    t.resolve_all();
    assert_eq!(t.counters(d, "+1/+1"), 0);
    assert_eq!(t.pt(d).0, 3);
}

/// Puts the real card `name` onto the battlefield as `p`'s commander.
fn commander(t: &mut TestGame, p: PlayerId, name: &str) -> ObjectId {
    let id = t.battlefield(p, name);
    t.g.objects[id.0 as usize].is_commander = true;
    t.g.dirty = true;
    t.settle();
    id
}

/// P0 casts Fight for the Throne: a +1/+1 counter on `mine`, which then fights `theirs`.
fn fight_for_the_throne(t: &mut TestGame, mine: ObjectId, theirs: ObjectId) {
    supported("Fight for the Throne");
    t.lands(P0, "Forest", 2);
    let spell = t.hand(P0, "Fight for the Throne");
    t.cast(P0, spell)
        .targets(&[Entity::Object(mine), Entity::Object(theirs)])
        .go();
    t.resolve();
}

#[test]
fn fight_for_the_throne_checks_its_commander_as_the_creature_dies() {
    cr!("603.4", "603.7");
    // "When the creature an opponent controls dies this turn, if you control your
    // commander, you become the monarch.": an intervening "if" of a delayed triggered
    // ability, checked as the creature dies. P0 controls no commander then (Grizzly Bears
    // kills P1's Llanowar Elves), so the ability doesn't trigger, and a commander that
    // enters later doesn't make P0 the monarch.
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let elves = t.battlefield(P1, "Llanowar Elves");
    fight_for_the_throne(&mut t, bears, elves);
    assert!(t.in_graveyard(P1, "Llanowar Elves"));
    assert_eq!(t.stack_len(), 0, "{}", t.dump_log());
    commander(&mut t, P0, "Hill Giant");
    t.resolve_all();
    assert_eq!(t.g.monarch, None);
    // With the commander on the battlefield as the creature dies: P0 becomes the monarch.
    let mut t = TestGame::new(2);
    commander(&mut t, P0, "Hill Giant");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let elves = t.battlefield(P1, "Llanowar Elves");
    fight_for_the_throne(&mut t, bears, elves);
    assert_eq!(t.stack_len(), 1, "{}", t.dump_log());
    t.resolve_all();
    assert_eq!(t.g.monarch, Some(P0));
}

#[test]
fn fight_for_the_throne_looks_back_at_a_commander_dying_in_the_fight() {
    cr!("603.4", "603.10", "603.10a");
    interp!("lookback-intervening-if-sees-the-board-before");
    // P0's commander (Grizzly Bears, 3/3 with the counter) fights P1's Hill Giant (3/3):
    // both die at once. The game looks back at the battlefield immediately before the
    // event, where P0 controlled the commander, so the ability triggers; it checks again
    // as it resolves: with the commander back on the battlefield by then, P0 becomes the
    // monarch, and without it, nothing happens.
    for back_in_response in [false, true] {
        let mut t = TestGame::new(2);
        let cmd = commander(&mut t, P0, "Grizzly Bears");
        let giant = t.battlefield(P1, "Hill Giant");
        fight_for_the_throne(&mut t, cmd, giant);
        assert!(t.in_graveyard(P0, "Grizzly Bears"));
        assert!(t.in_graveyard(P1, "Hill Giant"));
        assert_eq!(t.stack_len(), 1, "{}", t.dump_log());
        if back_in_response {
            commander(&mut t, P0, "Gray Ogre");
        }
        t.resolve_all();
        let monarch = back_in_response.then_some(P0);
        assert_eq!(t.g.monarch, monarch, "{}", t.dump_log());
    }
}

#[test]
fn xiras_delayed_ability_checks_the_egg_counter_as_the_creature_dies() {
    cr!("603.4", "603.7", "603.10a");
    // Xira, the Golden Sting: "Whenever Xira attacks, put an egg counter on another target
    // creature without an egg counter on it. When that creature dies, if it has an egg
    // counter on it, draw a card and create a 1/1 black Insect creature token with
    // flying." The delayed ability's intervening "if" is checked as the creature dies,
    // against the creature as it last existed: with its egg counter removed first, the
    // ability doesn't trigger at all; with it, it triggers and resolves.
    supported("Xira, the Golden Sting");
    for keeps_counter in [true, false] {
        let mut t = TestGame::new(2);
        let xira = t.battlefield(P0, "Xira, the Golden Sting");
        let bears = t.battlefield(P1, "Grizzly Bears");
        t.answer_targets(P0, &[Entity::Object(bears)]);
        t.attack(&[(xira, P1.into())], &[]);
        assert_eq!(t.counters(bears, "egg"), 1);
        if !keeps_counter {
            t.g.remove_counters(Entity::Object(bears), "egg", 1);
            t.settle();
        }
        let hand = t.hand_size(P0);
        t.g.destroy(bears, None);
        t.settle();
        assert_eq!(t.stack_len(), keeps_counter as usize, "{}", t.dump_log());
        t.resolve_all();
        assert_eq!(
            t.hand_size(P0),
            hand + keeps_counter as usize,
            "{keeps_counter}"
        );
    }
}

#[test]
fn the_appearance_is_kept_only_for_an_intervening_if_that_can_look_back() {
    interp!("lookback-intervening-if-sees-the-board-before");
    // The look-back snapshot of a zone change keeps how every permanent looked
    // (`LookbackSnapshot::appearance`) only while a triggered ability that can look back
    // and has an intervening "if" functions, or a delayed one waits: Gatekeeper of
    // Malakir's "When this creature enters, if it was kicked, ..." never looks back.
    for name in ["Gatekeeper of Malakir", "Drizzt Do'Urden"] {
        supported(name);
    }
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Gatekeeper of Malakir");
    assert!(t.g.lookback_snapshot().appearance.is_none());
    let d = t.battlefield(P0, "Drizzt Do'Urden");
    assert!(t.g.lookback_snapshot().appearance.is_some());
    // Fight for the Throne's delayed ability ("When the creature an opponent controls dies
    // this turn, if you control your commander, ..."), with no other such ability left.
    t.g.destroy(d, None);
    t.settle();
    t.resolve_all();
    assert!(t.g.lookback_snapshot().appearance.is_none());
    // (Grizzly Bears fights a Wall of Stone, a 0/8: neither dies, and the ability waits.)
    let bears = t.battlefield(P0, "Grizzly Bears");
    let wall = t.battlefield(P1, "Wall of Stone");
    fight_for_the_throne(&mut t, bears, wall);
    assert_eq!(t.g.delayed_triggers.len(), 1, "{}", t.dump_log());
    assert!(t.g.lookback_snapshot().appearance.is_some());
}
