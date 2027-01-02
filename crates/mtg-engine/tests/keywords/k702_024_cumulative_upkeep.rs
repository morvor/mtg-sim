//! CR 702.24 Cumulative upkeep.

use crate::common_k702_011_017::*;
use crate::common_k702_018_026::*;
use mtg_engine::decision::Decision;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

const CU: &str = "Cumulative Upkeep";

/// Advances to `p`'s next upkeep and puts the upkeep triggers on the stack.
fn next_upkeep(t: &mut TestGame, p: PlayerId) {
    let other = if p == P0 { P1 } else { P0 };
    if t.g.turn.active == p {
        t.advance_to(other, Step::Upkeep);
    }
    t.advance_to(p, Step::Upkeep);
    t.settle();
}

/// Number of "Pay ...?" questions asked of `p` so far.
fn pay_questions(t: &TestGame, p: PlayerId) -> usize {
    t.asked()
        .iter()
        .filter(|(q, d)| {
            *q == p && matches!(d, Decision::YesNo { prompt, .. } if prompt.starts_with("Pay"))
        })
        .count()
}

fn untapped_lands(t: &TestGame, p: PlayerId) -> usize {
    t.g.battlefield
        .iter()
        .filter(|id| {
            let o = t.g.obj(**id);
            o.controller == p && o.is(types::CardType::Land) && !o.tapped
        })
        .count()
}

#[test]
fn cumulative_upkeep_cost_grows_with_age_counters() {
    cr!("702.24", "702.24a");
    ruling!(
        "Arctic Wolves",
        "Paying cumulative upkeep is always optional. If it’s not paid, the permanent with cumulative upkeep is sacrificed. Partial payments of the total cumulative upkeep cost can’t be made"
    );
    assert_supported("Arctic Wolves");
    let mut t = TestGame::new(2);
    let wolves = t.battlefield(P0, "Arctic Wolves");
    t.lands(P0, "Forest", 3);
    // First upkeep: one age counter, pay {2}.
    next_upkeep(&mut t, P0);
    assert_eq!(triggers_on_stack(&t, CU), 1);
    t.answer_yes(P0, true);
    t.resolve();
    assert!(t.on_battlefield(wolves));
    assert_eq!(t.counters(wolves, "age"), 1);
    assert_eq!(untapped_lands(&t, P0), 1);
    // Second upkeep: two age counters, {4} — three lands can't pay it, and nothing is
    // paid partially.
    next_upkeep(&mut t, P0);
    t.answer_yes(P0, true);
    t.resolve();
    assert!(!t.on_battlefield(wolves));
    assert!(t.in_graveyard(P0, "Arctic Wolves"));
    assert_eq!(untapped_lands(&t, P0), 3);
}

#[test]
fn declining_to_pay_sacrifices_it_after_the_age_counter() {
    cr!("702.24a");
    ruling!(
        "Revered Unicorn",
        "it will still get an age counter before being sacrificed"
    );
    let mut t = TestGame::new(2);
    let unicorn = t.battlefield(P0, "Revered Unicorn");
    t.lands(P0, "Plains", 2);
    next_upkeep(&mut t, P0);
    t.answer_yes(P0, false);
    t.resolve();
    assert!(!t.on_battlefield(unicorn));
    assert!(t.in_graveyard(P0, "Revered Unicorn"));
    // As it last existed on the battlefield, it had an age counter.
    assert_eq!(t.g.obj(unicorn).counter("age"), 1);
    assert_eq!(untapped_lands(&t, P0), 2);
}

#[test]
fn it_triggers_only_in_its_controllers_upkeep() {
    cr!("702.24a");
    let mut t = TestGame::new(2);
    let wolves = t.battlefield(P0, "Arctic Wolves");
    t.advance_to(P1, Step::Upkeep);
    t.settle();
    assert_eq!(triggers_on_stack(&t, CU), 0);
    assert_eq!(t.counters(wolves, "age"), 0);
}

#[test]
fn nothing_happens_if_it_left_the_battlefield() {
    cr!("702.24a");
    let mut t = TestGame::new(2);
    let wolves = t.battlefield(P0, "Arctic Wolves");
    t.lands(P0, "Forest", 2);
    next_upkeep(&mut t, P0);
    assert_eq!(triggers_on_stack(&t, CU), 1);
    t.g.destroy(wolves, None);
    t.answer_yes(P0, true);
    t.resolve_all();
    assert_eq!(pay_questions(&t, P0), 0);
    assert_eq!(untapped_lands(&t, P0), 2);
}

#[test]
fn a_choice_in_the_cost_is_made_for_each_age_counter() {
    cr!("702.24a");
    let mut t = TestGame::new(2);
    let nishoba = t.battlefield(P0, "Arctic Nishoba");
    t.g.add_counters(Entity::Object(nishoba), "age", 1, None);
    // Two age counters after this upkeep's: {G} or {W}, twice — pay {G}{W}.
    t.lands(P0, "Forest", 1);
    t.lands(P0, "Plains", 1);
    next_upkeep(&mut t, P0);
    t.answer_yes(P0, true);
    t.resolve();
    assert!(t.on_battlefield(nishoba));
    assert_eq!(t.counters(nishoba, "age"), 2);
    assert_eq!(untapped_lands(&t, P0), 0);
}

#[test]
fn a_life_cost_is_paid_once_per_age_counter() {
    cr!("702.24a");
    assert_supported("Decomposition");
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Walking Corpse");
    let aura = t.battlefield(P0, "Decomposition");
    t.g.attach(aura, Entity::Object(bears));
    t.g.add_counters(Entity::Object(bears), "age", 2, None);
    next_upkeep(&mut t, P0);
    t.answer_yes(P0, true);
    t.resolve();
    assert!(t.on_battlefield(bears));
    assert_eq!(t.life(P0), 17);
}

#[test]
fn an_action_can_be_the_cost() {
    cr!("702.24a");
    ruling!("Braid of Fire", "\"Add {R}\" is a cost");
    assert_supported("Braid of Fire");
    let mut t = TestGame::new(2);
    let braid = t.battlefield(P0, "Braid of Fire");
    t.g.add_counters(Entity::Object(braid), "age", 2, None);
    next_upkeep(&mut t, P0);
    t.answer_yes(P0, true);
    t.resolve();
    assert!(t.on_battlefield(braid));
    assert_eq!(t.g.player(P0).mana_pool.count(ManaType::R), 3);
}

#[test]
fn an_opponent_is_chosen_for_each_age_counter() {
    cr!("702.24a");
    ruling!(
        "Wall of Shards",
        "you may choose a different opponent for each age counter, or you can choose the same opponent multiple times"
    );
    assert_supported("Wall of Shards");
    let mut t = TestGame::new(3);
    // "Cumulative upkeep—An opponent gains 1 life."
    let wall = t.battlefield(P0, "Wall of Shards");
    t.g.add_counters(Entity::Object(wall), "age", 1, None);
    next_upkeep(&mut t, P0);
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[Entity::Player(P1)]);
    t.answer_choose(P0, &[Entity::Player(P2)]);
    t.resolve();
    assert!(t.on_battlefield(wall));
    assert_eq!((t.life(P0), t.life(P1), t.life(P2)), (20, 21, 21));
}

#[test]
fn drawing_cards_as_the_cost() {
    cr!("702.24a");
    ruling!(
        "Psychic Vortex",
        "Psychic Vortex’s cumulative upkeep ability has you draw cards as a cost"
    );
    let mut t = TestGame::new(2);
    let vortex = t.battlefield(P0, "Psychic Vortex");
    t.g.add_counters(Entity::Object(vortex), "age", 1, None);
    let hand = t.hand_size(P0);
    next_upkeep(&mut t, P0);
    t.answer_yes(P0, true);
    t.resolve();
    assert!(t.on_battlefield(vortex));
    assert_eq!(t.hand_size(P0), hand + 2);
}

/// What each of several age counters has done is one event, for abilities that trigger on "one or
/// more" of something and for effects that add to it.
#[test]
fn what_is_done_for_each_age_counter_is_done_at_once() {
    cr!("702.24a", "603.2c", "608.2f", "614.5");
    interp!("cost-for-each-age-counter-is-one-event");
    ruling!(
        "Varchild's War-Riders",
        "you can put the Survivor tokens onto the battlefield under the control of different players"
    );
    ruling!(
        "Sheltering Ancient",
        "but you can also choose the same creature multiple times"
    );
    ruling!(
        "Wall of Shards",
        "you may choose a different opponent for each age counter, or you can choose the same opponent multiple times"
    );
    ruling!(
        "Jötun Grunt",
        "you may choose a different graveyard for each age counter"
    );
    let tokens = |t: &TestGame, p: PlayerId| {
        let its = |o: &&ObjectId| t.g.obj(**o).controller == p && t.g.obj(**o).is_token();
        t.g.battlefield.iter().filter(its).count()
    };
    // "Have an opponent create a 1/1 red Survivor creature token.": two for P1, one for P2, with
    // "Whenever one or more tokens you control enter, put a +1/+1 counter on this creature." and
    // P1's "... those tokens plus an additional Food token are created instead."
    let mut t = TestGame::new(3);
    let riders = t.battlefield(P0, "Varchild's War-Riders");
    let elves = [P1, P2].map(|p| t.battlefield(p, "Cloakwood Swarmkeeper"));
    t.battlefield(P1, "Peregrin Took");
    t.g.add_counters(riders.into(), "age", 2, None);
    next_upkeep(&mut t, P0);
    t.answer_yes(P0, true);
    for p in [P1, P2, P1] {
        t.answer_choose(P0, &[p.into()]);
    }
    t.resolve_all();
    assert_eq!([P1, P2].map(|p| tokens(&t, p)), [3, 1]);
    assert_eq!(elves.map(|e| t.counters(e, "+1/+1")), [1, 1]);
    // "An opponent gains 1 life.": the same, with "Whenever you gain life, put a +1/+1 counter on
    // this creature." and P1's "If you would gain life, you gain that much life plus 1 instead."
    let mut t = TestGame::new(3);
    let wall = t.battlefield(P0, "Wall of Shards");
    let cats = [P1, P2].map(|p| t.battlefield(p, "Ajani's Pridemate"));
    t.battlefield(P1, "Heron of Hope");
    t.g.add_counters(wall.into(), "age", 2, None);
    next_upkeep(&mut t, P0);
    t.answer_yes(P0, true);
    for p in [P1, P2, P1] {
        t.answer_choose(P0, &[p.into()]);
    }
    t.resolve_all();
    assert!(t.on_battlefield(wall));
    assert_eq!([P0, P1, P2].map(|p| t.life(p)), [20, 23, 21]);
    assert_eq!(cats.map(|c| t.counters(c, "+1/+1")), [1, 1]);
    // What an effect has happen instead of that life gain is done before the game goes on: "If you
    // would gain life, draw that many cards instead."
    let mut t = TestGame::new(2);
    let wall = t.battlefield(P0, "Wall of Shards");
    t.battlefield(P1, "Nefarious Lich");
    t.g.add_counters(wall.into(), "age", 1, None);
    next_upkeep(&mut t, P0);
    let had = t.hand_size(P1);
    t.answer_yes(P0, true);
    t.resolve();
    assert!(t.on_battlefield(wall));
    assert_eq!((t.life(P1), t.hand_size(P1)), (20, had + 2));
    // "Put a +1/+1 counter on a creature an opponent controls.", with "Whenever one or more +1/+1
    // counters are put on this creature, draw a card." and "... that many plus one ... instead."
    let mut t = TestGame::new(2);
    let ancient = t.battlefield(P0, "Sheltering Ancient");
    let professor = t.battlefield(P1, "Pensive Professor");
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.battlefield(P1, "Hardened Scales");
    t.g.add_counters(ancient.into(), "age", 2, None);
    next_upkeep(&mut t, P0);
    let had = t.hand_size(P1);
    t.answer_yes(P0, true);
    for c in [professor, bears, professor] {
        t.answer_choose(P0, &[c.into()]);
    }
    t.resolve_all();
    assert_eq!([professor, bears].map(|c| t.counters(c, "+1/+1")), [3, 2]);
    assert_eq!(t.hand_size(P1), had + 1);
    // "Put two cards from a single graveyard on the bottom of their owner's library.", with
    // "Whenever one or more creature cards leave your graveyard, create a ... Bat".
    let mut t = TestGame::new(2);
    let grunt = t.battlefield(P0, "Jötun Grunt");
    t.battlefield(P0, "Desecrated Tomb");
    let cards: Vec<ObjectId> = (0..4).map(|_| t.graveyard(P0, "Grizzly Bears")).collect();
    t.g.add_counters(grunt.into(), "age", 1, None);
    next_upkeep(&mut t, P0);
    t.answer_yes(P0, true);
    for two in cards.chunks(2) {
        t.answer_choose(P0, &[two[0].into(), two[1].into()]);
    }
    t.resolve_all();
    assert_eq!(t.g.player(P0).graveyard.len(), 0);
    assert_eq!(tokens(&t, P0), 1);
}

/// The question whether to pay says what all the age counters ask for.
#[test]
fn the_question_says_what_is_paid_for_all_the_age_counters() {
    cr!("702.24a");
    let question = |name: &str, counters: u32| {
        let mut t = TestGame::new(2);
        let c = t.battlefield(P0, name);
        t.g.add_counters(c.into(), "age", counters - 1, None);
        next_upkeep(&mut t, P0);
        for p in [P0, P1] {
            t.battlefield(p, "Hill Giant");
            for _ in 0..6 {
                t.graveyard(p, "Ornithopter");
            }
        }
        let from = t.asked().len();
        t.resolve();
        let asked = t.asked().split_off(from);
        let mut asked = asked.into_iter().filter_map(|(_, d)| match d {
            Decision::YesNo { prompt, .. } => Some(prompt),
            _ => None,
        });
        asked.next().unwrap()
    };
    for (name, counters, asked) in [
        ("Karplusan Minotaur", 1, "Flip a coin?"),
        ("Karplusan Minotaur", 3, "Flip three coins?"),
        ("Psychic Vortex", 1, "Draw a card?"),
        ("Psychic Vortex", 3, "Draw three cards?"),
        ("Glacial Chasm", 3, "Pay 6 life?"),
        ("Wall of Shards", 1, "Have an opponent gain 1 life?"),
        ("Wall of Shards", 2, "Have an opponent gain 1 life twice?"),
        (
            "Varchild's War-Riders",
            3,
            "Have an opponent create a 1/1 red Survivor creature token three times?",
        ),
    ] {
        assert_eq!(question(name, counters), asked, "{name}");
    }
}

/// "An opponent gains 1 life": an opponent who can't gain life can't be chosen for it (CR 119.7).
#[test]
fn an_opponent_who_cant_gain_life_isnt_chosen_to() {
    cr!("119.7", "118.3", "702.24a");
    for counters in [1, 2] {
        let mut t = TestGame::new(3);
        let wall = t.battlefield(P0, "Wall of Shards");
        // "Your opponents can't gain life."
        t.battlefield(P2, "Erebos, God of the Dead");
        t.g.add_counters(wall.into(), "age", counters - 1, None);
        next_upkeep(&mut t, P0);
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[P1.into()]);
        t.answer_choose(P0, &[P1.into()]);
        t.resolve_all();
        assert!(t.on_battlefield(wall));
        assert_eq!([P1, P2].map(|p| t.life(p)), [20, 20 + counters as i32]);
        let offers = t.offered().into_iter().filter_map(|(_, d)| match d {
            Decision::ChooseEntities { candidates, .. } => Some(candidates),
            _ => None,
        });
        assert_eq!(offers.last(), Some(vec![P2.into()]));
    }
    // With no one who can, it can't be paid.
    let mut t = TestGame::new(2);
    let wall = t.battlefield(P0, "Wall of Shards");
    t.battlefield(P0, "Erebos, God of the Dead");
    next_upkeep(&mut t, P0);
    t.answer_yes(P0, true);
    t.resolve_all();
    assert!(!t.on_battlefield(wall));
}

/// "Draw a card." for each of three age counters is an instruction to draw three cards.
#[test]
fn cards_drawn_for_each_age_counter_are_one_draw_of_several() {
    cr!("702.24a", "121.2a", "118.11");
    interp!("cost-for-each-age-counter-is-one-event");
    ruling!(
        "Alms Collector",
        "count how many times the word “draw” is used"
    );
    ruling!(
        "Quantum Riddler",
        "applies to that entire instruction, not the individual card draws"
    );
    // The age counters, a permanent and whose it is, and the cards that P0 and P1 draw.
    for (age, with, whose, drawn) in [
        (1, "Alms Collector", P1, (1, 0)),
        (3, "Alms Collector", P1, (1, 1)),
        (3, "Quantum Riddler", P0, (4, 0)),
        (3, "Quantum Riddler", P1, (3, 0)),
    ] {
        let mut t = TestGame::new(2);
        let vortex = t.battlefield(P0, "Psychic Vortex");
        t.battlefield(whose, with);
        if age > 1 {
            t.g.add_counters(vortex.into(), "age", age - 1, None);
        }
        next_upkeep(&mut t, P0);
        let had = t.hand_size(P1);
        assert_eq!(t.hand_size(P0), 0);
        t.answer_yes(P0, true);
        t.resolve();
        assert!(t.on_battlefield(vortex));
        let now = (t.hand_size(P0), t.hand_size(P1) - had);
        assert_eq!(now, drawn, "{with}, {age}");
    }
}

#[test]
fn counters_put_on_as_the_cost() {
    cr!("702.24a");
    assert_supported("Aboroth");
    let mut t = TestGame::new(2);
    let aboroth = t.battlefield(P0, "Aboroth");
    for (upkeep, total) in [(1, 1), (2, 3), (3, 6)] {
        next_upkeep(&mut t, P0);
        t.answer_yes(P0, true);
        t.resolve();
        assert_eq!(t.counters(aboroth, "age"), upkeep);
        assert_eq!(t.counters(aboroth, "-1/-1"), total);
    }
    assert_eq!(t.pt(aboroth), (3, 3));
}

#[test]
fn each_instance_triggers_and_counts_all_age_counters() {
    cr!("702.24b");
    ruling!(
        "Mana Chains",
        "each cumulative upkeep ability will count the total number of age counters on the permanent at the time that ability resolves"
    );
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    for _ in 0..2 {
        let chains = t.battlefield(P0, "Mana Chains");
        t.g.attach(chains, Entity::Object(bears));
    }
    t.g.recompute();
    assert_eq!(keyword_count(&t, bears, KeywordKind::CumulativeUpkeep), 2);
    t.lands(P0, "Island", 3);
    next_upkeep(&mut t, P0);
    assert_eq!(triggers_on_stack(&t, CU), 2);
    // The first puts on the first age counter and costs {1}.
    t.answer_yes(P0, true);
    t.resolve();
    assert_eq!(t.counters(bears, "age"), 1);
    assert_eq!(untapped_lands(&t, P0), 2);
    // The second puts on the second one and costs {1} for each of the two.
    t.answer_yes(P0, true);
    t.resolve();
    assert_eq!(t.counters(bears, "age"), 2);
    assert_eq!(untapped_lands(&t, P0), 0);
    assert!(t.on_battlefield(bears));
}
