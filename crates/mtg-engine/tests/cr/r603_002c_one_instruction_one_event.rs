//! CR 603.2c: "one or more" abilities trigger once for what one instruction does.
//!
//! "Whenever you put one or more counters on [something]" names no kind of counter, so
//! counters of several kinds put on it at the same time (as it enters, by proliferating, by
//! one "put") trigger it once; "that much" is all of them, "each of those kinds" every kind.
//! One "put" on several objects is one event for an ability about "one or more" of them, and
//! one "create" of several kinds of tokens for "one or more tokens"; two of either are two.

use crate::r614_audit_common::*;
use mtg_engine::decision::{Agent, Answer, Decision};
use mtg_engine::game::Game;
use mtg_engine::object::StackKind;
use mtg_engine::testing::*;
use mtg_engine::types::counters;
use mtg_engine::*;

const FANGS: &str = "Unexpected Fangs";
const LIFELINK: &str = "lifelink";

/// How many triggered abilities of `source` are on the stack.
fn triggers_of(t: &TestGame, source: ObjectId) -> usize {
    t.g.stack
        .iter()
        .filter(|id| {
            t.g.obj(**id).stack.as_ref().is_some_and(
                |si| matches!(&si.kind, StackKind::Triggered { source: s, .. } if *s == source),
            )
        })
        .count()
}

/// `on` has one counter of each of these kinds.
fn with_counters(t: &mut TestGame, on: Entity, kinds: &[&str]) {
    for k in kinds {
        let has = match on {
            Entity::Object(o) => &mut t.g.objects[o.0 as usize].counters,
            Entity::Player(p) => &mut t.g.players[p.idx()].counters,
        };
        has.insert((*k).into(), 1);
    }
    t.g.dirty = true;
}

/// P0 proliferates (by Steady Progress), choosing `on`; the spell alone resolves.
fn proliferate(t: &mut TestGame, on: &[Entity]) {
    cast(t, P0, "Steady Progress", &[]);
    t.answer_choose(P0, on);
    t.resolve();
    t.settle();
}

#[test]
fn a_permanent_entering_with_two_kinds_of_counters_triggers_once_for_both() {
    cr!("603.2c", "122.6");
    interp!("counters-of-several-kinds-put-at-once");
    interp!("entering-counters-one-event");
    ruling!(
        "All Will Be One",
        "This might be due to a spell or ability resolving, a permanent you control entering the battlefield with counters, or combat damage from a source with toxic, infect, or wither."
    );
    for name in ["All Will Be One", "Torbran, Thane of Red Fell"] {
        supported(name);
    }
    // Perennation: "Return target permanent card from your graveyard to the battlefield with
    // a hexproof counter and an indestructible counter on it."
    for torbran in [false, true] {
        let mut t = TestGame::new(2);
        let one = t.battlefield(P0, "All Will Be One");
        if torbran {
            t.battlefield(P0, "Torbran, Thane of Red Fell");
        }
        let bears = t.graveyard(P0, "Grizzly Bears");
        cast(&mut t, P0, "Perennation", &[obj(bears)]);
        t.answer_targets(P0, &[Entity::Player(P1)]);
        t.resolve();
        t.settle();
        assert_eq!(triggers_of(&t, one), 1);
        t.resolve_all();
        // One damage for each counter, dealt at once: Torbran adds 2 to it once.
        assert_eq!(t.life(P1), if torbran { 20 - 4 } else { 20 - 2 });
    }
}

#[test]
fn proliferating_two_kinds_triggers_once_for_each_permanent_and_player() {
    cr!("603.2c", "701.34a");
    interp!("counters-of-several-kinds-put-at-once");
    ruling!(
        "Steady Progress",
        "If a player or permanent has more than one kind of counter on it, and you choose for it to get additional counters, it must get one of each kind of counter it already has."
    );
    ruling!(
        "Generous Patron",
        "If you put one or more counters on multiple creatures you don't control at the same time, such as by supporting two different creatures you don't control, Generous Patron's last ability triggers for each of those creatures."
    );
    supported("Generous Patron");
    let mut t = TestGame::new(3);
    let one = t.battlefield(P0, "All Will Be One");
    let patron = t.battlefield(P0, "Generous Patron");
    let mine = t.battlefield(P0, "Grizzly Bears");
    let theirs = t.battlefield(P1, "Craw Wurm");
    let kinds = [counters::PLUS1, LIFELINK];
    let given = [obj(mine), obj(theirs), P1.into(), P2.into()];
    with_counters(&mut t, obj(mine), &kinds);
    with_counters(&mut t, obj(theirs), &kinds);
    with_counters(&mut t, P1.into(), &[counters::POISON, counters::ENERGY]);
    with_counters(&mut t, P2.into(), &[counters::POISON]);
    proliferate(&mut t, &given);
    // For each of the two creatures and the two players; Generous Patron for P1's creature.
    assert_eq!(triggers_of(&t, one), 4);
    assert_eq!(triggers_of(&t, patron), 1);
    for (e, n) in given.iter().zip([2, 2, 2, 1]) {
        let has = match e {
            Entity::Object(o) => t.g.obj(*o).counters.clone(),
            Entity::Player(p) => t.g.player(*p).counters.clone(),
        };
        assert_eq!(has.values().sum::<u32>(), 2 * n, "{e:?}");
    }
    let hand = t.hand_size(P0);
    t.resolve_all();
    assert_eq!(t.hand_size(P0), hand + 1);
}

#[test]
fn each_time_you_proliferate_is_an_event_of_its_own() {
    cr!("603.2c", "701.34a");
    ruling!(
        "Contagion Engine",
        "As Contagion Engine's activated ability resolves, you'll complete an entire proliferate action, then you'll complete a second proliferate action."
    );
    ruling!(
        "Expansion Algorithm",
        "If you proliferate multiple times, you don't have to choose the same set of players and/or permanents to get additional counters each time."
    );
    for name in [
        "Contagion Engine",
        "Expansion Algorithm",
        "Tekuthal, Inquiry Dominus",
        "The Great Goblin",
    ] {
        supported(name);
    }
    // The Great Goblin: "Whenever you put one or more counters on a Goblin, Orc, or Army you
    // control, The Great Goblin deals 2 damage to target opponent."
    let goblin_with_two_kinds = |t: &mut TestGame| {
        let great = t.battlefield(P0, "The Great Goblin");
        with_counters(t, obj(great), &[counters::PLUS1, LIFELINK]);
        great
    };
    // "{4}, {T}: Proliferate twice."
    let mut t = TestGame::new(2);
    let great = goblin_with_two_kinds(&mut t);
    let engine = t.battlefield(P0, "Contagion Engine");
    t.lands(P0, "Wastes", 4);
    t.activate(P0, engine, 0, &[]).unwrap();
    t.answer_choose(P0, &[obj(great)]);
    t.answer_choose(P0, &[obj(great)]);
    t.resolve();
    t.settle();
    assert_eq!(t.counters(great, LIFELINK), 3);
    assert_eq!(triggers_of(&t, great), 2);
    // "Proliferate X times."
    let mut t = TestGame::new(2);
    let great = goblin_with_two_kinds(&mut t);
    let algorithm = t.hand(P0, "Expansion Algorithm");
    t.lands(P0, "Island", 5);
    t.cast(P0, algorithm).x(3).go();
    for _ in 0..3 {
        t.answer_choose(P0, &[obj(great)]);
    }
    t.resolve();
    t.settle();
    assert_eq!(t.counters(great, LIFELINK), 4);
    assert_eq!(triggers_of(&t, great), 3);
    // "If you would proliferate, proliferate twice instead."
    let mut t = TestGame::new(2);
    let great = goblin_with_two_kinds(&mut t);
    t.battlefield(P0, "Tekuthal, Inquiry Dominus");
    t.answer_choose(P0, &[obj(great)]);
    proliferate(&mut t, &[obj(great)]);
    assert_eq!(t.counters(great, LIFELINK), 3);
    assert_eq!(triggers_of(&t, great), 2);
}

#[test]
fn one_instruction_puts_its_kinds_of_counters_at_once_and_two_instructions_dont() {
    cr!("603.2c", "608.2c");
    interp!("counters-of-several-kinds-put-at-once");
    ruling!(
        "Call of the Death-Dweller",
        "You could target a single creature card with Call of the Death-Dweller. In this case, you’ll put both counters on that creature."
    );
    // "Put a +1/+1 counter and a lifelink counter on target creature."
    let mut t = TestGame::new(2);
    let great = t.battlefield(P0, "The Great Goblin");
    cast(&mut t, P0, FANGS, &[obj(great)]);
    t.resolve();
    t.settle();
    assert_eq!(t.counters(great, LIFELINK), 1);
    assert_eq!(triggers_of(&t, great), 1);
    t.resolve_all();
    assert_eq!(t.life(P1), 18);
    // The same instruction after another one: "Another target creature gains indestructible
    // until end of turn. Put a +1/+1 counter and a lifelink counter on that creature and a
    // +1/+1 counter and a lifelink counter on Arwen."
    let mut t = TestGame::new(2);
    let one = t.battlefield(P0, "All Will Be One");
    let great = t.battlefield(P0, "The Great Goblin");
    supported("Arwen, Mortal Queen");
    let arwen = t.enter(P0, "Arwen, Mortal Queen");
    t.g.objects[arwen.0 as usize].summoning_sick = false;
    t.resolve_all();
    let life = t.life(P1);
    t.lands(P0, "Wastes", 1);
    t.activate(P0, arwen, 0, &[obj(great)]).unwrap();
    t.resolve();
    t.settle();
    assert_eq!(t.counters(arwen, LIFELINK), 1);
    assert_eq!(triggers_of(&t, great), 1);
    assert_eq!(triggers_of(&t, one), 2, "one for each of the creatures");
    t.answer_targets(P0, &[Entity::Player(P1)]);
    t.resolve_all();
    assert!(t.life(P1) <= life - 2);
    // After you pay {E}{E}{E}: "put two +1/+1 counters and a flying counter on target attacking
    // creature. It becomes an Angel in addition to its other types."
    let mut t = TestGame::new(2);
    supported("Guide of Souls");
    t.battlefield(P0, "Guide of Souls");
    let great = t.battlefield(P0, "The Great Goblin");
    t.g.add_counters(Entity::Player(P0), counters::ENERGY, 3, None);
    t.answer_yes(P0, true);
    t.answer_targets(P0, &[obj(great)]);
    t.attack(&[(great, Entity::Player(P1))], &[]);
    assert_eq!(t.counters(great, counters::PLUS1), 2);
    assert_eq!(t.counters(great, "flying"), 1);
    // 5 combat damage, and once "deals 2 damage to target opponent".
    assert_eq!(t.life(P1), 13, "{}", t.dump_log());
    // "Return ... to the battlefield. Put a deathtouch counter on either of them. Then put a
    // menace counter on either of them."
    let mut t = TestGame::new(2);
    let great = t.battlefield(P0, "The Great Goblin");
    let guide = t.graveyard(P0, "Goblin Guide");
    cast(&mut t, P0, "Call of the Death-Dweller", &[obj(guide)]);
    t.resolve();
    t.settle();
    let guide = t.g.current(guide);
    assert_eq!(t.counters(guide, "deathtouch"), 1);
    assert_eq!(t.counters(guide, "menace"), 1);
    assert_eq!(triggers_of(&t, great), 2);
}

#[test]
fn each_of_those_kinds_of_counters_is_every_kind_put_at_once() {
    cr!("603.2c", "122.6");
    interp!("counters-of-several-kinds-put-at-once");
    ruling!(
        "Bold Plagiarist",
        "Your opponent places the counters on both permanents."
    );
    for name in [
        "Aragorn, Company Leader",
        "Captain Marvel, Apex Avenger",
        "Bold Plagiarist",
        "Sagu Pummeler",
    ] {
        supported(name);
    }
    // "Renew — {4}{G}, Exile this card from your graveyard: Put two +1/+1 counters and a
    // reach counter on target creature." The trigger of `p`'s it causes targets `then`.
    let renew = |t: &mut TestGame, p: PlayerId, on: ObjectId, then: &[Entity]| {
        let pummeler = t.graveyard(p, "Sagu Pummeler");
        t.lands(p, "Forest", 5);
        t.activate(p, pummeler, 0, &[obj(on)]).unwrap();
        if !then.is_empty() {
            t.answer_targets(p, then);
        }
        t.resolve();
        t.settle();
    };
    let has = |t: &TestGame, o: ObjectId| (t.counters(o, counters::PLUS1), t.counters(o, "reach"));
    // "Whenever you put one or more counters on Aragorn, put one of each of those kinds of
    // counters on up to one other target creature."
    let mut t = TestGame::new(2);
    let aragorn = t.battlefield(P0, "Aragorn, Company Leader");
    let bears = t.battlefield(P0, "Grizzly Bears");
    renew(&mut t, P0, aragorn, &[obj(bears)]);
    assert_eq!(triggers_of(&t, aragorn), 1);
    t.resolve_all();
    assert_eq!(has(&t, aragorn), (2, 1));
    assert_eq!(has(&t, bears), (1, 1));
    // "Whenever you put one or more counters on another creature, if it's not a Kree, you may
    // put the same number and kind of counters on Captain Marvel."
    let mut t = TestGame::new(2);
    let marvel = t.battlefield(P0, "Captain Marvel, Apex Avenger");
    let bears = t.battlefield(P0, "Grizzly Bears");
    renew(&mut t, P0, bears, &[]);
    assert_eq!(triggers_of(&t, marvel), 1);
    t.answer_yes(P0, true);
    t.resolve_all();
    assert_eq!(has(&t, marvel), (2, 1));
    // "Whenever an opponent puts one or more counters on a creature they control, they put
    // the same number and kind of counters on this creature." P1 controls an All Will Be One:
    // P1 puts them on Bold Plagiarist, at once.
    let mut t = TestGame::new(2);
    t.set_step(P1, mtg_engine::turn::Step::PrecombatMain);
    let plagiarist = t.battlefield(P0, "Bold Plagiarist");
    let one = t.battlefield(P1, "All Will Be One");
    let bears = t.battlefield(P1, "Grizzly Bears");
    renew(&mut t, P1, bears, &[Entity::Player(P0)]);
    assert_eq!(triggers_of(&t, plagiarist), 1);
    assert_eq!(triggers_of(&t, one), 1);
    t.answer_targets(P1, &[Entity::Player(P0)]);
    t.resolve_all();
    assert_eq!(has(&t, plagiarist), (2, 1));
    assert_eq!(t.life(P0), 20 - 3 - 3);
}

#[test]
fn counters_for_each_kind_are_put_at_once() {
    cr!("603.2c", "608.2c");
    interp!("counters-of-several-kinds-put-at-once");
    ruling!(
        "Maulfist Revolutionary",
        "if a creature has two +1/+1 counters and a charge counter on it, it gets one +1/+1 counter and one charge counter."
    );
    for name in [
        "Powerful Broker",
        "Maulfist Revolutionary",
        "Vorel of the Hull Clade",
        "Fate Transfer",
    ] {
        supported(name);
    }
    // "{T}: For each kind of counter on target permanent or player, give that permanent or
    // player another counter of that kind."
    let mut t = TestGame::new(2);
    let patron = t.battlefield(P0, "Generous Patron");
    let broker = t.battlefield(P0, "Powerful Broker");
    let wurm = t.battlefield(P1, "Craw Wurm");
    with_counters(&mut t, obj(wurm), &[counters::PLUS1, "charge"]);
    t.activate(P0, broker, 0, &[obj(wurm)]).unwrap();
    t.resolve();
    t.settle();
    assert_eq!(t.counters(wurm, counters::PLUS1), 2);
    assert_eq!(t.counters(wurm, "charge"), 2);
    assert_eq!(triggers_of(&t, patron), 1);
    // "Double the number of each kind of counter on target artifact, creature, or land."
    let mut t = TestGame::new(2);
    let great = t.battlefield(P0, "The Great Goblin");
    let vorel = t.battlefield(P0, "Vorel of the Hull Clade");
    with_counters(&mut t, obj(great), &[counters::PLUS1, LIFELINK]);
    t.lands(P0, "Forest", 1);
    t.lands(P0, "Island", 1);
    t.activate(P0, vorel, 0, &[obj(great)]).unwrap();
    t.resolve();
    t.settle();
    assert_eq!(t.counters(great, counters::PLUS1), 2);
    assert_eq!(t.counters(great, LIFELINK), 2);
    assert_eq!(triggers_of(&t, great), 1);
    // "Move all counters from target creature onto another target creature."
    let mut t = TestGame::new(2);
    let great = t.battlefield(P0, "The Great Goblin");
    let wurm = t.battlefield(P1, "Craw Wurm");
    with_counters(&mut t, obj(wurm), &[counters::PLUS1, LIFELINK]);
    t.lands(P0, "Island", 1);
    cast(&mut t, P0, "Fate Transfer", &[obj(wurm), obj(great)]);
    t.resolve();
    t.settle();
    assert_eq!(t.counters(wurm, LIFELINK), 0);
    assert_eq!(t.counters(great, counters::PLUS1), 1);
    assert_eq!(t.counters(great, LIFELINK), 1);
    assert_eq!(triggers_of(&t, great), 1);
}

/// Answers for a player choosing one of two tokens for each of two counters: the first
/// token for both, or (`apart`) one for each.
struct TwoTokens {
    apart: bool,
    chosen: Vec<Entity>,
}

impl Agent for TwoTokens {
    fn decide(&mut self, _: &Game, _: PlayerId, d: &Decision) -> Answer {
        let Decision::ChooseEntities { candidates, .. } = d else {
            return Answer::Default;
        };
        let i = (self.apart && !self.chosen.is_empty()) as usize;
        self.chosen.push(candidates[i]);
        Answer::Entities(vec![candidates[i]])
    }
}

#[test]
fn counters_of_two_kinds_put_on_one_of_two_tokens_or_on_both() {
    cr!("603.2c", "608.2c");
    interp!("counters-of-several-kinds-put-at-once");
    supported("All Will Be One");
    // "Create two 1/1 blue Fish creature tokens with "This token can't be blocked." Then for
    // each kind of counter among creatures you control, put a counter of that kind on either
    // of those tokens."
    for apart in [false, true] {
        let mut t = TestGame::new(2);
        let one = t.battlefield(P0, "All Will Be One");
        let bears = t.battlefield(P0, "Grizzly Bears");
        with_counters(&mut t, obj(bears), &[counters::PLUS1, LIFELINK]);
        cast(&mut t, P0, "Exotic Pets", &[]);
        let chosen = vec![];
        t.g.agents.0.lock().unwrap()[P0.idx()] = Box::new(TwoTokens { apart, chosen });
        t.resolve();
        t.settle();
        let on: Vec<u32> = t
            .named_on_battlefield("Fish Token")
            .iter()
            .map(|f| t.counters(*f, counters::PLUS1) + t.counters(*f, LIFELINK))
            .collect();
        assert_eq!(on, if apart { [1, 1] } else { [2, 0] });
        // Once for each of the tokens given counters.
        assert_eq!(triggers_of(&t, one), if apart { 2 } else { 1 });
    }
}

#[test]
fn the_first_time_counters_are_put_on_a_creature_is_once_for_two_kinds() {
    cr!("603.2c", "603.4");
    interp!("counters-of-several-kinds-put-at-once");
    for name in ["Danny Pink", "Stalwart Successor"] {
        supported(name);
    }
    // "Creatures you control have \"Whenever one or more counters are put on this creature
    // for the first time each turn, draw a card.\""
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Danny Pink");
    let bears = t.battlefield(P0, "Grizzly Bears");
    cast(&mut t, P0, FANGS, &[obj(bears)]);
    let hand = t.hand_size(P0);
    t.resolve_all();
    assert_eq!(t.counters(bears, LIFELINK), 1);
    assert_eq!(t.hand_size(P0), hand + 1);
    // "Whenever one or more counters are put on a creature you control, if it's the first
    // time counters have been put on that creature this turn, put a +1/+1 counter on that
    // creature." The counter it puts isn't the first.
    let mut t = TestGame::new(2);
    let successor = t.battlefield(P0, "Stalwart Successor");
    let bears = t.battlefield(P0, "Grizzly Bears");
    cast(&mut t, P0, FANGS, &[obj(bears)]);
    t.resolve();
    t.settle();
    assert_eq!(triggers_of(&t, successor), 1);
    t.resolve_all();
    assert_eq!(t.counters(bears, counters::PLUS1), 2);
    assert_eq!(t.counters(bears, LIFELINK), 1);
}

#[test]
fn one_put_on_several_objects_is_one_event_and_two_puts_are_two() {
    cr!("603.2c", "608.2c", "608.2f");
    interp!("counters-of-several-kinds-put-at-once");
    ruling!(
        "Winding Constrictor",
        "If an effect includes multiple instructions to put one or more counters on an artifact or creature, such as Lifecrafter's Gift does, Winding Constrictor's effect applies to each of those instructions."
    );
    for name in [
        "Invisible Woman, Sue Storm",
        "Juniper Order Ranger",
        "Captain America, Team Leader",
        "Arwen, Mortal Queen",
        "The Doctor, EMH",
    ] {
        supported(name);
    }
    // "Whenever you put one or more +1/+1 counters on one or more other Heroes you control,
    // you may create a 0/4 colorless Wall creature token with defender."
    let heroes = |t: &mut TestGame| {
        let sue = t.battlefield(P0, "Invisible Woman, Sue Storm");
        let soldier = t.battlefield(P0, "Winter Soldier, Bucky Barnes");
        (sue, soldier, t.battlefield(P0, "Flatman"))
    };
    // "Put two +1/+1 counters on target creature and two +1/+1 counters on another target
    // creature.", "Put a +1/+1 counter on target creature, two +1/+1 counters on another
    // target creature, and three +1/+1 counters on a third target creature."
    for (spell, three) in [("Stand Together", false), ("Incremental Growth", true)] {
        let mut t = TestGame::new(2);
        let (sue, soldier, flatman) = heroes(&mut t);
        let mut on = vec![obj(soldier), obj(flatman)];
        if three {
            on.insert(0, obj(t.battlefield(P1, "Craw Wurm")));
        }
        cast(&mut t, P0, spell, &on);
        t.resolve();
        t.settle();
        assert_eq!(t.counters(soldier, counters::PLUS1), 2, "{spell}");
        assert_eq!(triggers_of(&t, sue), 1, "{spell}");
    }
    // "Whenever another creature you control enters, put a +1/+1 counter on that creature and
    // a +1/+1 counter on ~.", and after another instruction: "Whenever another Hero you
    // control enters, it gains vigilance and haste until end of turn. Put a +1/+1 counter on
    // that Hero and a +1/+1 counter on Captain America."
    for name in ["Juniper Order Ranger", "Captain America, Team Leader"] {
        let mut t = TestGame::new(2);
        let (sue, ..) = heroes(&mut t);
        let watcher = t.battlefield(P0, name);
        let ant_man = t.enter(P0, "Ant-Man, Scott Lang");
        t.settle();
        t.resolve();
        t.settle();
        assert_eq!(t.counters(ant_man, counters::PLUS1), 1, "{name}");
        assert_eq!(t.counters(watcher, counters::PLUS1), 1, "{name}");
        assert_eq!(triggers_of(&t, sue), 1, "{name}");
    }
    // "Put a +1/+1 counter and a lifelink counter on that creature and a +1/+1 counter and a
    // lifelink counter on Arwen.", Arwen and the Bears being Heroes (Maskwood Nexus).
    let mut t = TestGame::new(2);
    let (sue, ..) = heroes(&mut t);
    t.battlefield(P0, "Maskwood Nexus");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let arwen = t.enter(P0, "Arwen, Mortal Queen");
    t.resolve_all();
    t.lands(P0, "Wastes", 1);
    t.activate(P0, arwen, 0, &[obj(bears)]).unwrap();
    t.resolve();
    t.settle();
    assert_eq!(t.counters(bears, counters::PLUS1), 1);
    assert_eq!(t.counters(arwen, counters::PLUS1), 1);
    assert_eq!(triggers_of(&t, sue), 1);
    // "Put a +1/+1 counter on target creature, then put a +1/+1 counter on each creature you
    // control with a +1/+1 counter on it.", and the same in two sentences.
    for name in ["Lifecrafter's Gift", "The Doctor, EMH"] {
        let mut t = TestGame::new(2);
        let (sue, soldier, _) = heroes(&mut t);
        if name == "The Doctor, EMH" {
            t.answer_targets(P0, &[obj(soldier)]);
            t.enter(P0, name);
            t.settle();
        } else {
            cast(&mut t, P0, name, &[obj(soldier)]);
        }
        t.resolve();
        t.settle();
        assert_eq!(t.counters(soldier, counters::PLUS1), 2, "{name}");
        assert_eq!(triggers_of(&t, sue), 2, "{name}");
    }
}

#[test]
fn one_put_that_names_an_object_twice_puts_both_counters_on_it_at_once() {
    cr!("608.2f", "614.5");
    interp!("counters-of-several-kinds-put-at-once");
    interp!("for-each-tokens-counters-life-one-event");
    for name in ["Ich-Tekik, Salvage Splicer", "Call the Spirit Dragons"] {
        supported(name);
    }
    // "Whenever an artifact is put into a graveyard from the battlefield, put a +1/+1 counter
    // on Ich-Tekik and a +1/+1 counter on each Golem you control.", Ich-Tekik being a Golem
    // too (Maskwood Nexus): two counters at once, to which Hardened Scales adds one.
    let mut t = TestGame::new(2);
    let tekik = t.battlefield(P0, "Ich-Tekik, Salvage Splicer");
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.battlefield(P0, "Maskwood Nexus");
    t.battlefield(P0, "Hardened Scales");
    let relic = t.battlefield(P1, "Darksteel Relic");
    t.g.sacrifice(relic, P1);
    t.resolve_all();
    assert_eq!(t.counters(bears, counters::PLUS1), 2);
    assert_eq!(t.counters(tekik, counters::PLUS1), 3);
    // "At the beginning of your upkeep, for each color, put a +1/+1 counter on a Dragon you
    // control of that color.": a white and blue Dragon is chosen for both colors.
    let mut t = TestGame::new(2);
    let ojutai = t.battlefield(P0, "Dragonlord Ojutai");
    t.battlefield(P0, "Call the Spirit Dragons");
    t.battlefield(P0, "Hardened Scales");
    t.battlefield(P0, "All Will Be One");
    for p in [P0, P1] {
        t.library_top(p, "Island");
        t.library_top(p, "Island");
    }
    let start = t.g.turn.number;
    t.g.run_until(10_000, |g| {
        g.turn.number > start && g.turn.active == P0 && g.turn.step == mtg_engine::turn::Step::Draw
    });
    assert_eq!(t.counters(ojutai, counters::PLUS1), 3, "{}", t.dump_log());
    // "All Will Be One deals that much damage to target opponent": once, three.
    assert_eq!(t.life(P1), 17, "{}", t.dump_log());
}

#[test]
fn one_create_of_several_kinds_of_tokens_is_one_event_and_two_creates_are_two() {
    cr!("603.2c", "608.2c");
    interp!("for-each-tokens-counters-life-one-event");
    for name in [
        "A Killer Among Us",
        "Liberated Livestock",
        "Subspace Anomaly",
        "Marneus Calgar",
        "Peregrin Took",
    ] {
        supported(name);
    }
    // "Whenever one or more tokens you control enter, draw a card."
    let with_marneus = || {
        let mut t = TestGame::new(2);
        let marneus = t.battlefield(P0, "Marneus Calgar");
        (t, marneus)
    };
    // "When this enchantment enters, create a 1/1 white Human creature token, a 1/1 blue
    // Merfolk creature token, and a 1/1 red Goblin creature token. Then secretly choose
    // Human, Merfolk, or Goblin."
    let (mut t, marneus) = with_marneus();
    let champion = t.battlefield(P0, "Woodland Champion");
    t.enter(P0, "A Killer Among Us");
    t.settle();
    t.resolve();
    t.settle();
    for token in ["Human Token", "Merfolk Token", "Goblin Token"] {
        assert_eq!(t.named_on_battlefield(token).len(), 1, "{token}");
    }
    assert_eq!(triggers_of(&t, marneus), 1);
    // "Whenever one or more tokens you control enter, put that many +1/+1 counters on this
    // creature."
    assert_eq!(triggers_of(&t, champion), 1);
    t.resolve_all();
    assert_eq!(t.counters(champion, counters::PLUS1), 3);
    // "When this creature dies, create a 1/1 white Cat creature token with lifelink, a 1/1
    // white Bird creature token with flying, and a 2/4 white Ox creature token. For each of
    // those tokens, [...]."
    let (mut t, marneus) = with_marneus();
    let livestock = t.battlefield(P0, "Liberated Livestock");
    t.g.sacrifice(livestock, P0);
    t.settle();
    t.resolve();
    t.settle();
    for token in ["Cat Token", "Bird Token", "Ox Token"] {
        assert_eq!(t.named_on_battlefield(token).len(), 1, "{token}");
    }
    assert_eq!(triggers_of(&t, marneus), 1);
    // "If one or more tokens would be created under your control, those tokens plus an
    // additional Food token are created instead.": once for each of those instructions.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Peregrin Took");
    t.enter(P0, "A Killer Among Us");
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Food Token").len(), 1);
    let livestock = t.battlefield(P0, "Liberated Livestock");
    t.g.sacrifice(livestock, P0);
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Ox Token").len(), 1);
    assert_eq!(t.named_on_battlefield("Food Token").len(), 2);
    // "Create two 1/1 red Officer creature tokens. Create a tapped Planet land token named
    // New Planet with [...]."
    let (mut t, marneus) = with_marneus();
    let anomaly = t.battlefield(P0, "Subspace Anomaly");
    t.lands(P0, "Plains", 5);
    t.activate(P0, anomaly, 1, &[]).unwrap();
    t.resolve();
    t.settle();
    assert_eq!(t.named_on_battlefield("Officer Token").len(), 2);
    assert_eq!(t.named_on_battlefield("New Planet").len(), 1);
    assert_eq!(triggers_of(&t, marneus), 2);
}
