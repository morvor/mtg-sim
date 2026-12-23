//! CR 608.2h: information an effect requires from an object it "has moved ... from a public
//! zone to a hidden zone" is the object's last known information, and so is that from an
//! object that's "no longer in" "the public zone it was expected to be in".

use crate::r600_examples_common::*;
use crate::r608_each_player_common::*;
use mtg_engine::ability::*;
use mtg_engine::decision::Answer;
use mtg_engine::game::Variant;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

fn commander_game() -> TestGame {
    TestGame::with_config(
        2,
        GameConfig {
            variant: Variant::Commander,
            starting_life: 40,
            ..Default::default()
        },
    )
}

/// First Responder ("At the beginning of your end step, you may return another creature you
/// control to its owner's hand, then put a number of +1/+1 counters equal to that creature's
/// power on this creature.") returns `back` at P0's end step; its +1/+1 counters.
fn responds(t: &mut TestGame, back: ObjectId) -> u32 {
    supported("First Responder");
    let c = t.battlefield(P0, "First Responder");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[Entity::Object(back)]);
    // (Before the end step's other triggers, such as unearth's.)
    t.answer(P0, DecisionKind::Order, Answer::Indices(vec![1, 0]));
    t.advance_to_step(Step::End);
    t.settle();
    t.resolve_all();
    assert!(!t.on_battlefield(back), "returned");
    t.counters(c, "+1/+1")
}

/// Chittering Host, a 5/6 melded at the beginning of P0's combat.
fn chittering_host(t: &mut TestGame) -> ObjectId {
    t.battlefield(P0, "Graf Rats");
    t.battlefield(P0, "Midnight Scavengers");
    t.set_step(P0, Step::PrecombatMain);
    t.advance_to_step(Step::BeginningOfCombat);
    t.settle();
    t.resolve_all();
    let host = t.named_on_battlefield("Chittering Host")[0];
    assert_eq!(t.pt(host), (5, 6));
    host
}

fn add_counters(t: &mut TestGame, id: ObjectId, n: u32) {
    t.g.add_counters(Entity::Object(id), "+1/+1", n, None);
    t.g.recompute();
}

#[test]
fn a_returned_creatures_power_is_what_it_was_on_the_battlefield() {
    cr!("608.2h");
    // Counters and static abilities.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Glorious Anthem");
    let b = t.battlefield(P0, "Grizzly Bears");
    add_counters(&mut t, b, 1);
    assert_eq!(responds(&mut t, b), 4);
    assert_eq!(t.zone(b), Zone::Hand(P0));
    // A copy.
    let mut t = TestGame::new(2);
    let g = t.battlefield(P1, "Hill Giant");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[Entity::Object(g)]);
    let k = t.enter(P0, "Clone");
    assert_eq!(t.pt(k), (3, 3));
    assert_eq!(responds(&mut t, k), 3);
    assert_eq!(t.zone(k), Zone::Hand(P0));
    // A face-down 2/2 whose card is a 5/4.
    let mut t = TestGame::new(2);
    let d = t.battlefield(P0, "Abomination of Gudul");
    assert!(mtg_engine::facedown::turn_face_down(&mut t.g, d));
    t.g.recompute();
    assert_eq!(t.pt(d), (2, 2));
    add_counters(&mut t, d, 1);
    assert_eq!(responds(&mut t, d), 3);
    // A token, which ceases to exist in the hand (CR 111.7).
    let mut t = TestGame::new(2);
    t.lands(P0, "Forest", 3);
    let s = t.hand(P0, "Call of the Herd");
    t.cast(P0, s).go();
    t.resolve_all();
    let e = t.g.permanents().find(|o| o.is_token()).unwrap().id;
    add_counters(&mut t, e, 1);
    assert_eq!(responds(&mut t, e), 4);
}

#[test]
fn a_melded_permanents_power_is_read_once() {
    cr!("608.2h", "713.8c");
    let mut t = TestGame::new(2);
    let host = chittering_host(&mut t);
    add_counters(&mut t, host, 1);
    // Not Graf Rats's power and Midnight Scavengers's.
    assert_eq!(responds(&mut t, host), 6);
    assert_eq!(t.hand_size(P0), 2);
}

/// The creature goes somewhere other than its owner's hand: it isn't in "the public zone it
/// was expected to be in" there.
#[test]
fn a_creature_put_somewhere_else_instead_is_read_as_it_last_existed_too() {
    cr!("608.2h", "614.6");
    // A commander, put into the command zone instead.
    cr!("903.9b");
    let mut t = commander_game();
    let c = t.battlefield(P0, "Isamaru, Hound of Konda");
    t.g.objects[c.0 as usize].is_commander = true;
    add_counters(&mut t, c, 1);
    let responder = t.battlefield(P0, "First Responder");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[Entity::Object(c)]);
    t.answer_yes(P0, true);
    t.advance_to_step(Step::End);
    t.settle();
    t.resolve_all();
    assert_eq!(t.zone(c), Zone::Command);
    assert_eq!(t.counters(responder, "+1/+1"), 3);
    // An unearthed creature, exiled instead.
    cr!("702.84a");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.lands(P0, "Swamp", 1);
    let z = t.graveyard(P0, "Dregscape Zombie");
    t.activate(P0, z, 0, &[]).unwrap();
    t.resolve_all();
    let z = t.g.current(z);
    add_counters(&mut t, z, 1);
    assert_eq!(t.pt(z), (3, 2));
    assert_eq!(responds(&mut t, z), 3);
    assert_eq!(t.zone(z), Zone::Exile);
}

/// "It", the ability's source itself, with +1/+1 counters: returned, or put into the command
/// zone instead.
#[test]
fn the_source_returned_is_read_as_it_last_existed() {
    cr!("608.2h", "903.9b");
    ruling!(
        "Riders of the Mark",
        "Use Riders of the Mark's toughness as it last existed on the battlefield to determine how many 1/1 white Human Soldier creature tokens to create."
    );
    supported("Riders of the Mark");
    for instead in [false, true] {
        let mut t = commander_game();
        let r = t.battlefield(P0, "Riders of the Mark");
        t.g.objects[r.0 as usize].is_commander = true;
        add_counters(&mut t, r, 2);
        t.attack(&[(r, Entity::Player(P1))], &[]);
        t.answer_yes(P0, instead);
        t.advance_to_step(Step::End);
        t.settle();
        t.resolve_all();
        let to = if instead {
            Zone::Command
        } else {
            Zone::Hand(P0)
        };
        assert_eq!(t.zone(r), to);
        let soldiers = t.g.permanents().filter(|o| o.is_token()).count();
        assert_eq!(soldiers, 6, "a 9/6");
    }
}

/// "For each Plains returned this way": the lands that were Plains on the battlefield.
#[test]
fn lands_returned_this_way_are_what_they_were_on_the_battlefield() {
    cr!("608.2h", "305.6");
    // Prismatic Omen: "Lands you control are every basic land type in addition to their
    // other types."
    let sweep = |name: &str, land: &str, n: usize, target: bool| {
        supported(name);
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        t.battlefield(P0, "Prismatic Omen");
        t.lands(P0, land, n);
        let a = t.battlefield(P0, "Forest");
        let b = t.battlefield(P0, "Forest");
        let bears = t.battlefield(P0, "Grizzly Bears");
        let s = t.hand(P0, name);
        t.answer_choose(P0, &[Entity::Object(a), Entity::Object(b)]);
        let c = t.cast(P0, s);
        if target {
            c.target(Entity::Object(bears)).go();
        } else {
            c.go();
        }
        t.resolve_all();
        assert_eq!(t.zone(a), Zone::Hand(P0), "{name}");
        assert_eq!(t.zone(b), Zone::Hand(P0), "{name}");
        (t, bears)
    };
    let (t, bears) = sweep("Charge Across the Araba", "Plains", 5, false);
    assert_eq!(t.pt(bears), (4, 4));
    let (t, bears) = sweep("Plow Through Reito", "Plains", 2, true);
    assert_eq!(t.pt(bears), (4, 4));
    let (t, bears) = sweep("Barrel Down Sokenzan", "Mountain", 3, true);
    assert!(!t.on_battlefield(bears), "4 damage");
}

/// The same for instructions players perform together, and for shuffling into a library.
#[test]
fn any_instruction_that_moves_objects_to_a_hidden_zone() {
    cr!("608.2h");
    let mine = || you_choose(creature_you_control());
    let gain = |v: fn(Box<Sel>) -> Value| Effect::GainLife {
        who: PlayerRef::You,
        n: v(Box::new(Sel::Var(vars::IT))),
    };
    let cast = |body: Effect, counters: &[(PlayerId, u32)]| {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        let ids: Vec<ObjectId> = counters
            .iter()
            .map(|(p, n)| {
                let b = t.battlefield(*p, "Grizzly Bears");
                add_counters(&mut t, b, *n);
                b
            })
            .collect();
        cast_body(&mut t, body);
        t.resolve_all();
        for b in ids {
            assert!(!t.zone(b).is_public(), "in {:?}", t.zone(b));
        }
        (t.life(P0), t.life(P1))
    };
    // "Each player returns a creature they control to its owner's hand, then gains life equal
    // to its power."
    let returns = Effect::Move {
        what: mine(),
        to: Destination::zone(ZoneKind::Hand),
    };
    let body = each_player(Effect::Seq(vec![returns, gain(Value::PowerOf)]));
    assert_eq!(cast(body, &[(P0, 1), (P1, 3)]), (23, 25));
    // "Shuffle a creature you control into its owner's library, then gain life equal to its
    // toughness."
    for shuffle in [
        Effect::ShuffleInto { what: mine() },
        Effect::ShuffleIntoLibrary {
            what: mine(),
            library: PlayerRef::You,
        },
    ] {
        let body = Effect::Seq(vec![shuffle, gain(Value::ToughnessOf)]);
        assert_eq!(cast(body, &[(P0, 1)]), (23, 20));
    }
}

/// A melded commander put into the command zone instead splits up: its commander card goes
/// there, its other card to the hand (CR 903.9c).
#[test]
fn a_melded_commander_that_splits_up_is_read_as_it_last_existed() {
    cr!("608.2h", "903.9c");
    let mut t = commander_game();
    let host = chittering_host(&mut t);
    let rats = t.obj(host).merged_with[0];
    for o in [host, rats] {
        t.g.objects[o.0 as usize].is_commander = true;
    }
    let responder = t.battlefield(P0, "First Responder");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[Entity::Object(host)]);
    t.answer_yes(P0, true);
    t.advance_to_step(Step::End);
    t.settle();
    t.resolve_all();
    assert_eq!(t.zone(host), Zone::Command);
    assert_eq!(t.hand_size(P0), 1);
    assert_eq!(t.counters(responder, "+1/+1"), 5);
}
