//! One "for each" instruction, one event (`for_each_events.rs`; register
//! `for-each-tokens-counters-life-one-event`): the tokens, counters and life one
//! instruction creates, puts or gains "for each" of several players or objects are one
//! creation, one putting of counters on each object and one life gain, whatever shape the
//! instruction compiles to, so an additive replacement effect applies to it once.

use crate::r_s01_common::{attack_with, custom_card, stack_library, supported, with_subtype};
use mtg_engine::decision::Answer;
use mtg_engine::events::Event;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::{counters, subtype_lists};
use mtg_engine::*;

fn foods(t: &TestGame, p: PlayerId) -> usize {
    with_subtype(t, p, "Food").len()
}

fn treasures(t: &TestGame, p: PlayerId) -> usize {
    with_subtype(t, p, "Treasure").len()
}

#[test]
fn endless_ranks_of_hydra_creates_its_tokens_for_each_opponent_as_one_creation() {
    // "For each opponent, you create a 2/1 black Villain creature token with menace."
    // (compiled to a repetition): with Peregrin Took ("If one or more tokens would be
    // created under your control, those tokens plus an additional Food token are created
    // instead."), three Villains and one Food.
    cr!("608.2f", "614.1a", "614.5");
    interp!("for-each-tokens-counters-life-one-event");
    supported("Endless Ranks of HYDRA");
    supported("Peregrin Took");
    let mut t = TestGame::new(4);
    t.set_step(P0, Step::PrecombatMain);
    t.battlefield(P0, "Peregrin Took");
    t.lands(P0, "Swamp", 4);
    let s = t.hand(P0, "Endless Ranks of HYDRA");
    t.cast(P0, s).go();
    t.resolve_all();
    assert_eq!(with_subtype(&t, P0, "Villain").len(), 3);
    assert_eq!(foods(&t, P0), 1);
}

#[test]
fn wurmquake_creates_the_rest_of_its_wurms_together() {
    cr!("608.2f", "614.1a", "614.5");
    interp!("for-each-tokens-counters-life-one-event");
    ruling!(
        "Wurmquake",
        "The first token that Wurmquake creates as it resolves is created and enters the battlefield before the rest of them, then you create a number of tokens equal to the number of opponents with three of more poison counters and they enter the battlefield at the same time."
    );
    supported("Wurmquake");
    // Three opponents with three or more poison counters: one Wurm, then three Wurms
    // together; Peregrin Took adds a Food to each of the two creations.
    let mut t = TestGame::new(4);
    t.set_step(P0, Step::PrecombatMain);
    t.battlefield(P0, "Peregrin Took");
    for p in [P1, P2, P3] {
        t.g.add_counters(Entity::Player(p), "poison", 3, None);
    }
    t.lands(P0, "Forest", 6);
    let w = t.hand(P0, "Wurmquake");
    t.cast(P0, w).go();
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Phyrexian Wurm Token").len(), 4);
    assert_eq!(foods(&t, P0), 2);
}

#[test]
fn tempting_contract_creates_your_treasures_as_one_creation() {
    // "At the beginning of your upkeep, each opponent may create a Treasure token. For
    // each opponent who does, you create a Treasure token." With Xorn ("If you would
    // create one or more Treasure tokens, instead create those tokens plus an additional
    // Treasure token."): your three Treasures are one creation, so four. Each opponent's
    // Treasure is their own creation (each is a different "you"): the opponent with a
    // Xorn gets two.
    cr!("608.2f", "614.1a", "614.5", "101.4");
    interp!("for-each-tokens-counters-life-one-event");
    ruling!(
        "Tempting Contract",
        "Then you create your Treasure tokens all at the same time."
    );
    supported("Tempting Contract");
    supported("Xorn");
    let mut t = TestGame::new(4);
    t.battlefield(P0, "Tempting Contract");
    t.battlefield(P0, "Xorn");
    t.battlefield(P2, "Xorn");
    t.advance_to(P0, Step::Upkeep);
    for p in [P1, P2, P3] {
        t.answer_yes(p, true);
    }
    t.resolve_all();
    assert_eq!(treasures(&t, P0), 4);
    assert_eq!(treasures(&t, P1), 1);
    assert_eq!(treasures(&t, P2), 2);
    assert_eq!(treasures(&t, P3), 1);
}

#[test]
fn brass_bounty_creates_its_treasures_as_one_creation() {
    // "For each land you control, create a Treasure token." (one creation with a count).
    cr!("608.2f", "614.1a");
    interp!("for-each-tokens-counters-life-one-event");
    supported("Brass's Bounty");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.battlefield(P0, "Xorn");
    t.lands(P0, "Mountain", 7);
    let s = t.hand(P0, "Brass's Bounty");
    t.cast(P0, s).go();
    t.resolve_all();
    assert_eq!(treasures(&t, P0), 8);
}

#[test]
fn blood_money_creates_its_treasures_as_one_creation() {
    // "Destroy all creatures. For each nontoken creature destroyed this way, you create a
    // tapped Treasure token." (compiled to a loop over the destroyed creatures). With
    // Worldwalker Helm ("If you would create one or more artifact tokens, instead create
    // those tokens plus an additional Map token."): three Bears destroyed, three tapped
    // Treasures and one Map.
    cr!("608.2f", "614.1a", "614.5");
    interp!("for-each-tokens-counters-life-one-event");
    supported("Blood Money");
    supported("Worldwalker Helm");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.battlefield(P0, "Worldwalker Helm");
    for _ in 0..3 {
        t.battlefield(P1, "Grizzly Bears");
    }
    t.lands(P0, "Swamp", 7);
    let s = t.hand(P0, "Blood Money");
    t.cast(P0, s).go();
    t.resolve_all();
    let tr = with_subtype(&t, P0, "Treasure");
    assert_eq!(tr.len(), 3);
    assert!(tr.iter().all(|o| t.obj(*o).tapped));
    assert_eq!(with_subtype(&t, P0, "Map").len(), 1);
}

#[test]
fn tempt_with_glory_your_counters_for_each_opponent_who_does_are_one_event() {
    // "Put a +1/+1 counter on each creature you control. Each opponent may put a +1/+1
    // counter on each creature they control. For each opponent who does, put a +1/+1
    // counter on each creature you control." With Hardened Scales ("If one or more +1/+1
    // counters would be put on a creature you control, that many plus one +1/+1 counters
    // are put on it instead.") and two opponents accepting: 1 + 1, then 2 + 1.
    cr!("608.2f", "614.1a", "614.5");
    interp!("for-each-tokens-counters-life-one-event");
    supported("Tempt with Glory");
    supported("Hardened Scales");
    let mut t = TestGame::new(3);
    t.set_step(P0, Step::PrecombatMain);
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.battlefield(P0, "Hardened Scales");
    t.battlefield(P1, "Grizzly Bears");
    t.battlefield(P2, "Grizzly Bears");
    t.answer_yes(P1, true);
    t.answer_yes(P2, true);
    t.lands(P0, "Plains", 6);
    let s = t.hand(P0, "Tempt with Glory");
    t.cast(P0, s).go();
    t.resolve_all();
    assert_eq!(t.obj_now(bears).counter(counters::PLUS1), 5);
}

#[test]
fn skullslither_worms_counters_for_each_opponent_who_cant_are_one_event() {
    // "When this creature enters, each opponent discards a card. For each opponent who
    // can't, put two +1/+1 counters on this creature." Two opponents with empty hands, and
    // Hardened Scales: 4 + 1.
    cr!("608.2f", "614.1a", "614.5");
    interp!("for-each-tokens-counters-life-one-event");
    supported("Skullslither Worm");
    let mut t = TestGame::new(3);
    t.battlefield(P0, "Hardened Scales");
    let worm = t.enter(P0, "Skullslither Worm");
    t.resolve_all();
    assert_eq!(t.obj_now(worm).counter(counters::PLUS1), 5);
}

#[test]
fn cruel_grimnarchs_life_for_each_opponent_who_cant_is_one_life_gain() {
    // "When this creature enters, each opponent discards a card. For each opponent who
    // can't, you gain 4 life." Two opponents with empty hands, and Heron of Hope ("If you
    // would gain life, you gain that much life plus 1 instead."): 8 + 1.
    cr!("608.2f", "614.1a", "614.5", "119.10");
    interp!("for-each-tokens-counters-life-one-event");
    ruling!(
        "Heron of Hope",
        "If you gain an amount of life \"for each\" of something or \"equal to the number\" of something, that life is gained as one event and the ability of Heron of Hope applies only once."
    );
    supported("Cruel Grimnarch");
    supported("Heron of Hope");
    let mut t = TestGame::new(3);
    t.battlefield(P0, "Heron of Hope");
    let before = t.life(P0);
    t.enter(P0, "Cruel Grimnarch");
    t.resolve_all();
    assert_eq!(t.life(P0), before + 9);
}

#[test]
fn each_players_own_tokens_stay_their_own_creations() {
    // "Each player other than target player creates a 5/5 red Dragon creature token with
    // flying." (Death by Dragons) is a creation by each player: Peregrin Took adds a Food
    // to its controller's own only, and two players' identical tokens aren't combined.
    cr!("608.2f", "614.1a", "101.4");
    interp!("for-each-tokens-counters-life-one-event");
    supported("Death by Dragons");
    let mut t = TestGame::new(4);
    t.set_step(P0, Step::PrecombatMain);
    t.battlefield(P0, "Peregrin Took");
    t.battlefield(P1, "Peregrin Took");
    t.lands(P0, "Mountain", 6);
    let s = t.hand(P0, "Death by Dragons");
    t.cast(P0, s).target(Entity::Player(P3)).go();
    t.resolve_all();
    for (p, dragons, food) in [(P0, 1, 1), (P1, 1, 1), (P2, 1, 0), (P3, 0, 0)] {
        assert_eq!(with_subtype(&t, p, "Dragon").len(), dragons, "{p:?}");
        assert_eq!(foods(&t, p), food, "{p:?}");
    }
}

#[test]
fn furygale_flockings_tokens_for_each_opponent_are_each_opponents_own() {
    // "For each opponent, create two 3/3 blue and red Elemental creature tokens with flying
    // that attack that opponent this turn if able. They gain haste until end of turn." A
    // later instruction refers to each opponent's tokens, so each opponent's two are a
    // creation of their own (made at the same time as the others'): Anointed Procession
    // ("If an effect would create one or more tokens under your control, it creates twice
    // that many of those tokens instead.") doubles each opponent's two, and all four attack
    // that opponent, not eight the first opponent and two each of the others.
    cr!("608.2f", "614.1a", "508.1d");
    interp!("for-each-tokens-counters-life-one-event");
    ruling!(
        "Furygale Flocking",
        "Each of the tokens must attack the appropriate player if able"
    );
    ruling!(
        "Anointed Procession",
        "If the effect creating the tokens instructs you to do something with those tokens at a later time, like exiling them at the end of combat, you’ll do that for all the tokens."
    );
    supported("Furygale Flocking");
    supported("Anointed Procession");
    let mut t = TestGame::new(4);
    t.set_step(P0, Step::PrecombatMain);
    t.battlefield(P0, "Anointed Procession");
    t.lands(P0, "Mountain", 10);
    let s = t.hand(P0, "Furygale Flocking");
    t.cast(P0, s).go();
    t.resolve_all();
    let els = with_subtype(&t, P0, "Elemental");
    assert_eq!(els.len(), 12);
    assert!(els
        .iter()
        .all(|e| t.obj_now(*e).has_keyword(keywords::KeywordKind::Haste)));
    // Declaring no attackers is corrected to each token attacking its opponent.
    t.answer(P0, DecisionKind::Attackers, Answer::Attackers(vec![]));
    t.advance_to(P0, Step::DeclareBlockers);
    let combat = t.g.combat.as_ref().expect("combat");
    let mut by_player = [0; 4];
    for e in &els {
        match combat.attack_target(*e) {
            Some(Entity::Player(p)) => by_player[p.idx()] += 1,
            other => panic!("not attacking a player: {other:?}"),
        }
    }
    assert_eq!(by_player, [0, 4, 4, 4]);
}

#[test]
fn tempt_with_bunnies_your_rabbits_for_each_opponent_who_does_are_one_creation() {
    // "Draw a card and create a 1/1 white Rabbit creature token. Then each opponent may
    // draw a card and create a 1/1 white Rabbit creature token. For each opponent who
    // does, you draw a card and you create a 1/1 white Rabbit creature token." With
    // Peregrin Took ("If one or more tokens would be created under your control, those
    // tokens plus an additional Food token are created instead.") and two opponents
    // accepting: a Food with the first Rabbit, then one with the other two. (The ruling's "a
    // number of times" can be read as a creation for each opponent who accepted, 3 Foods:
    // see the entry.)
    cr!("608.2f", "614.1a", "614.5");
    interp!("for-each-tokens-counters-life-one-event");
    ruling!(
        "Tempt with Bunnies",
        "After each opponent has decided, the effect happens simultaneously for each one who accepted the offer. Then the effect happens again for you a number of times equal to the number of opponents who accepted."
    );
    supported("Tempt with Bunnies");
    let mut t = TestGame::new(3);
    t.set_step(P0, Step::PrecombatMain);
    t.battlefield(P0, "Peregrin Took");
    for p in [P0, P1, P2] {
        for _ in 0..4 {
            t.library_top(p, "Island");
        }
    }
    t.answer_yes(P1, true);
    t.answer_yes(P2, true);
    t.lands(P0, "Plains", 3);
    let s = t.hand(P0, "Tempt with Bunnies");
    t.cast(P0, s).go();
    t.resolve_all();
    let rabbits = |t: &TestGame, p: PlayerId| {
        t.g.battlefield
            .iter()
            .filter(|o| {
                t.g.obj(**o).controller == p
                    && t.g
                        .obj(**o)
                        .chars
                        .subtypes
                        .iter()
                        .any(|s| s.as_str() == "Rabbit")
            })
            .count()
    };
    assert_eq!(rabbits(&t, P0), 3, "{}", t.dump_log());
    assert_eq!(foods(&t, P0), 2, "{}", t.dump_log());
    assert_eq!(rabbits(&t, P1), 1);
    assert_eq!(rabbits(&t, P2), 1);
    // P0 drew three cards; each opponent one.
    assert_eq!(t.hand_size(P0), 3);
    assert_eq!(t.hand_size(P1), 1);
    assert_eq!(t.hand_size(P2), 1);
}

#[test]
fn clone_legions_copies_of_different_creatures_are_one_creation() {
    // "For each creature target player controls, create a token that's a copy of that
    // creature." P1 controls Grizzly Bears and a Hill Giant; with Peregrin Took ("If one
    // or more tokens would be created under your control, those tokens plus an additional
    // Food token are created instead."), P0 gets the two copies and one Food (engine-gaps
    // GI08: different tokens of one instruction are one creation too).
    cr!("608.2f", "614.1a", "614.5", "707.2");
    interp!("for-each-tokens-counters-life-one-event");
    supported("Clone Legion");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.battlefield(P0, "Peregrin Took");
    t.battlefield(P1, "Grizzly Bears");
    t.battlefield(P1, "Hill Giant");
    t.lands(P0, "Island", 9);
    let s = t.hand(P0, "Clone Legion");
    t.cast(P0, s).target(Entity::Player(P1)).go();
    t.resolve_all();
    let mine = |name: &str| {
        t.named_on_battlefield(name)
            .into_iter()
            .filter(|o| t.g.obj(*o).controller == P0)
            .count()
    };
    assert_eq!(mine("Grizzly Bears"), 1, "{}", t.dump_log());
    assert_eq!(mine("Hill Giant"), 1);
    assert_eq!(foods(&t, P0), 1, "{}", t.dump_log());
}

/// Answers `p`'s next choices of a creature type (Metallic Mimic: "As this creature enters,
/// choose a creature type.", "Each other creature you control of the chosen type enters with an
/// additional +1/+1 counter on it.").
fn name_types(t: &mut TestGame, p: PlayerId, types: &[&str]) {
    let all = &subtype_lists().creature;
    for name in types {
        let i = all.iter().position(|x| x == name).expect("creature type");
        t.answer(p, DecisionKind::Option, Answer::Index(i));
    }
}

/// "Whenever this creature attacks, for each attacking modified creature you control, create a
/// tapped and attacking token that's a copy of that creature." (Mirror-Style Master): one
/// creation too, though what each of the tokens attacks is chosen as it's created. Metallic
/// Mimic and Grizzly Bears, each with a +1/+1 counter, attack with the Master: with Peregrin
/// Took one Food, and the copy of the Mimic, for which Bear is chosen, isn't there yet as the
/// Bears enter.
#[test]
fn mirror_style_masters_attacking_copies_of_different_creatures_are_one_creation() {
    cr!("608.2f", "614.1a", "614.12", "508.4");
    interp!("for-each-tokens-counters-life-one-event");
    ruling!(
        "Mirror-Style Master",
        "All of the tokens enter the battlefield at the same time."
    );
    ruling!(
        "Metallic Mimic",
        "Creatures of the chosen type that enter the battlefield at the same time as Metallic Mimic won't enter with an additional +1/+1 counter."
    );
    supported("Mirror-Style Master");
    supported("Metallic Mimic");
    let mut t = TestGame::new(3);
    t.battlefield(P0, "Peregrin Took");
    let master = t.battlefield(P0, "Mirror-Style Master");
    name_types(&mut t, P0, &["Goblin", "Bear"]);
    let mimic = t.enter(P0, "Metallic Mimic");
    t.g.obj_mut(mimic).summoning_sick = false;
    let bears = t.battlefield(P0, "Grizzly Bears");
    for c in [bears, mimic] {
        t.g.add_counters(Entity::Object(c), counters::PLUS1, 1, None);
    }
    t.set_step(P0, Step::BeginningOfCombat);
    // The Mimic is sent at P1, as the Food would be if it were a creature, the Bears at P2.
    for p in [P1, P1, P2] {
        t.answer_choose(P0, &[Entity::Player(p)]);
    }
    let there = Entity::Player(P1);
    attack_with(&mut t, &[(master, there), (bears, there), (mimic, there)]);
    t.resolve_all();
    let combat = t.g.combat.as_ref().expect("combat");
    let mut sent = Vec::new();
    for name in ["Metallic Mimic", "Grizzly Bears"] {
        let copies = t.named_on_battlefield(name);
        let [_, copy] = copies[..] else {
            panic!("{copies:?}");
        };
        assert!(t.obj_now(copy).tapped);
        assert_eq!(t.counters(copy, counters::PLUS1), 0, "{name}");
        sent.push((name, combat.attack_target(copy)));
    }
    let at = |p| Some(Entity::Player(p));
    assert_eq!(
        sent,
        [("Metallic Mimic", at(P1)), ("Grizzly Bears", at(P2))]
    );
    let copy = t.named_on_battlefield("Metallic Mimic")[1];
    let named = t.g.obj(copy).choices.creature_type.as_deref();
    assert_eq!(named, Some("Bear"));
    assert_eq!(foods(&t, P0), 1, "{}", t.dump_log());
}

/// "Whenever this creature attacks, for each opponent, create a tapped token that's a copy of
/// the exiled card attacking that opponent." (Mardu Siegebreaker): what each token attacks is
/// part of what it's created as, so each opponent's is a creation of its own (with Peregrin
/// Took, a Food for each), but they're all created at the same time: of three copies of
/// Metallic Mimic, for each of which Shapeshifter is chosen, none enters with a counter from
/// another.
#[test]
fn tokens_sent_at_each_opponent_are_created_at_the_same_time() {
    cr!("608.2f", "614.1a", "614.12", "508.4");
    interp!("for-each-tokens-counters-life-one-event");
    ruling!(
        "Metallic Mimic",
        "Creatures of the chosen type that enter the battlefield at the same time as Metallic Mimic won't enter with an additional +1/+1 counter."
    );
    supported("Mardu Siegebreaker");
    let mut t = TestGame::new(4);
    t.battlefield(P0, "Peregrin Took");
    let mimic = t.battlefield(P0, "Metallic Mimic");
    t.answer_targets(P0, &[Entity::Object(mimic)]);
    let siegebreaker = t.enter(P0, "Mardu Siegebreaker");
    t.resolve_all();
    assert!(t.in_exile("Metallic Mimic"));
    name_types(&mut t, P0, &["Shapeshifter"; 3]);
    attack_with(&mut t, &[(siegebreaker, Entity::Player(P1))]);
    t.resolve_all();
    let combat = t.g.combat.as_ref().expect("combat");
    let copies = t.named_on_battlefield("Metallic Mimic");
    let sent: Vec<_> = copies.iter().map(|m| combat.attack_target(*m)).collect();
    assert_eq!(sent, [P1, P2, P3].map(|p| Some(Entity::Player(p))));
    for copy in copies {
        let named = t.g.obj(copy).choices.creature_type.as_deref();
        assert_eq!(named, Some("Shapeshifter"));
        assert_eq!(t.counters(copy, counters::PLUS1), 0, "{}", t.dump_log());
    }
    assert_eq!(foods(&t, P0), 3, "{}", t.dump_log());
}

#[test]
fn clone_legions_copies_get_one_thopter_from_stridehangar_whichever_kind_is_first() {
    // Stridehangar Automaton: "If one or more artifact tokens would be created under your
    // control, those tokens plus an additional 1/1 colorless Thopter artifact creature
    // token with flying are created instead." Clone Legion copies P1's Grizzly Bears (not
    // an artifact: the effect can't apply to that kind), Memnite and Phyrexian Walker (two
    // kinds it can apply to): one creation, so one Thopter (engine-gaps GI08; before the
    // review of gaps-fixes-1 each later kind it could apply to got a Thopter).
    cr!("608.2f", "614.1a", "614.5", "707.2");
    interp!("for-each-tokens-counters-life-one-event");
    supported("Clone Legion");
    supported("Stridehangar Automaton");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.battlefield(P0, "Stridehangar Automaton");
    t.battlefield(P1, "Grizzly Bears");
    t.battlefield(P1, "Memnite");
    t.battlefield(P1, "Phyrexian Walker");
    t.lands(P0, "Island", 9);
    let s = t.hand(P0, "Clone Legion");
    t.cast(P0, s).target(Entity::Player(P1)).go();
    t.resolve_all();
    let tokens = |name: &str| {
        t.g.permanents()
            .filter(|o| o.controller == P0 && o.is_token() && o.chars.name == name)
            .count()
    };
    assert_eq!(tokens("Grizzly Bears"), 1, "{}", t.dump_log());
    assert_eq!(tokens("Memnite"), 1);
    assert_eq!(tokens("Phyrexian Walker"), 1);
    assert_eq!(with_subtype(&t, P0, "Thopter").len(), 1, "{}", t.dump_log());

    // With Peregrin Took too ("those tokens plus an additional Food token"): applied to
    // the Bears first, its Food is an artifact token, so Stridehangar Automaton applies to
    // that kind's creation, and to none of the later kinds: one Food, one Thopter.
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.battlefield(P0, "Stridehangar Automaton");
    t.battlefield(P0, "Peregrin Took");
    t.battlefield(P1, "Grizzly Bears");
    t.battlefield(P1, "Memnite");
    t.lands(P0, "Island", 9);
    let s = t.hand(P0, "Clone Legion");
    t.cast(P0, s).target(Entity::Player(P1)).go();
    t.resolve_all();
    assert_eq!(foods(&t, P0), 1, "{}", t.dump_log());
    assert_eq!(with_subtype(&t, P0, "Thopter").len(), 1, "{}", t.dump_log());
}

#[test]
fn bestial_menaces_three_kinds_of_tokens_are_one_creation() {
    // "Create a 1/1 green Snake creature token, a 2/2 green Wolf creature token, and a 3/3
    // green Elephant creature token.": one instruction, one creation of three kinds of
    // tokens (compiled as one creation effect per kind). With Peregrin Took ("If one or
    // more tokens would be created under your control, those tokens plus an additional
    // Food token are created instead."), one Food, not three (engine-gaps, gaps-fixes-1's
    // review).
    cr!("608.2f", "614.1a", "614.5");
    interp!("for-each-tokens-counters-life-one-event");
    ruling!(
        "Peregrin Took",
        "Peregrin Took's first ability applies to all kinds of tokens that its controller creates, not just Food tokens."
    );
    supported("Bestial Menace");
    supported("Peregrin Took");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.battlefield(P0, "Peregrin Took");
    t.lands(P0, "Forest", 5);
    let s = t.hand(P0, "Bestial Menace");
    t.cast(P0, s).go();
    t.resolve_all();
    for kind in ["Snake", "Wolf", "Elephant"] {
        assert_eq!(with_subtype(&t, P0, kind).len(), 1, "{}", t.dump_log());
    }
    assert_eq!(foods(&t, P0), 1, "{}", t.dump_log());
}

#[test]
fn each_create_of_a_sentence_is_a_creation_of_its_own() {
    // One "create" naming two kinds of tokens is one creation (one Food with Peregrin
    // Took); two "create"s in one sentence are two instructions (CR 608.2c), two creations
    // (two Foods), whether or not their tokens differ in being tapped (Frost Fair Lure
    // Fish's "create two 1/1 blue Fish creature tokens and create two tapped Treasure
    // tokens": `r_p216_food.rs`).
    cr!("608.2c", "614.1a", "614.5");
    interp!("for-each-tokens-counters-life-one-event");
    interp!("create-verbs-of-one-sentence-separate-instructions");
    supported("Peregrin Took");
    for (text, foods_made) in [
        (
            "When this creature enters, create a Clue token and a Treasure token.",
            1,
        ),
        (
            "When this creature enters, create a Clue token and create a Treasure token.",
            2,
        ),
    ] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        t.battlefield(P0, "Peregrin Took");
        let card = crate::r_s01_common::custom_card(
            "Token Maker",
            "Creature — Human",
            "{1}",
            Some((1, 1)),
            text,
        );
        let maker = t.custom(P0, card, mtg_engine::object::Zone::Hand(P0));
        t.lands(P0, "Wastes", 1);
        t.cast(P0, maker).go();
        t.resolve_all();
        assert_eq!(with_subtype(&t, P0, "Clue").len(), 1, "{text}");
        assert_eq!(treasures(&t, P0), 1, "{text}");
        assert_eq!(foods(&t, P0), foods_made, "{text}: {}", t.dump_log());
    }
}

/// P0 casts council's dilemma card `name` with `lands` Forests, and each of the three players
/// votes for its option `vote` (0 or 1).
fn cast_council(t: &mut TestGame, name: &str, lands: usize, vote: usize) {
    supported(name);
    t.set_step(P0, Step::PrecombatMain);
    t.lands(P0, "Forest", lands);
    for p in [P0, P1, P2] {
        t.answer(p, DecisionKind::Option, Answer::Index(vote));
    }
    let spell = t.hand(P0, name);
    t.cast(P0, spell).go();
    t.resolve_all();
}

#[test]
fn travel_through_caradhras_finds_a_land_for_each_vote_in_one_search() {
    // "For each Redhorn Pass vote, search your library for a basic land card and put it onto
    // the battlefield tapped. If you search your library this way, shuffle."
    cr!("701.23h", "701.23f", "603.2c");
    interp!("tempt-with-discoverys-extra-lands-in-one-search");
    ruling!(
        "Aven Mindcensor",
        "the top four cards remain the same throughout the entire search"
    );
    // Three votes; the third basic land isn't among the top four cards, where P1's Aven
    // Mindcensor has P0 search, and doesn't get there once the other two are found.
    let library = ["Swamp", "Shock", "Plains", "Shock", "Mountain"];
    for (mindcensor, finds) in [(false, [1, 1, 1]), (true, [1, 1, 0])] {
        let mut t = TestGame::new(3);
        if mindcensor {
            t.battlefield(P1, "Aven Mindcensor");
        }
        t.custom(
            P0,
            custom_card(
                "Homeland Watch",
                "Enchantment",
                "{1}",
                None,
                "Whenever one or more lands you control enter, you gain 1 life.",
            ),
            Zone::Battlefield,
        );
        stack_library(&mut t, P0, &library);
        cast_council(&mut t, "Travel Through Caradhras", 6, 0);
        let found = ["Swamp", "Plains", "Mountain"].map(|n| t.named_on_battlefield(n).len());
        assert_eq!(found, finds, "{}", t.dump_log());
        // They entered together; one search, one shuffle.
        assert_eq!(t.life(P0), 21, "{}", t.dump_log());
        let count = |f: fn(&Event) -> bool| t.g.turn_events.iter().filter(|e| f(e)).count();
        assert_eq!(count(|e| matches!(e, Event::Searched { .. })), 1);
        assert_eq!(count(|e| matches!(e, Event::Shuffled { .. })), 1);
    }
}

#[test]
fn cards_chosen_for_each_vote_or_damage_move_together() {
    cr!("608.2f", "603.2c");
    interp!("tempt-with-discoverys-extra-lands-in-one-search");
    ruling!(
        "Desecrated Tomb",
        "You create one Bat token each time Desecrated Tomb’s ability triggers, no matter how many cards left your graveyard."
    );
    let bats = |t: &TestGame| with_subtype(t, P0, "Bat").len();
    // "For each Mines of Moria vote, return a card from your graveyard to your hand.": three
    // votes for two creature cards.
    let mut t = TestGame::new(3);
    t.battlefield(P0, "Desecrated Tomb");
    t.graveyard(P0, "Grizzly Bears");
    t.graveyard(P0, "Hill Giant");
    cast_council(&mut t, "Travel Through Caradhras", 6, 1);
    assert!(t.in_hand(P0, "Grizzly Bears") && t.in_hand(P0, "Hill Giant"));
    assert_eq!(bats(&t), 1, "{}", t.dump_log());
    // "Exile a card from your graveyard for each 1 damage prevented this way."
    supported("Immortal Coil");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Desecrated Tomb");
    t.battlefield(P0, "Immortal Coil");
    for _ in 0..4 {
        t.graveyard(P0, "Grizzly Bears");
    }
    let giant = t.battlefield(P1, "Hill Giant");
    t.g.deal_damage(giant, Entity::Player(P0), 3, false);
    t.resolve_all();
    assert_eq!(t.graveyard_size(P0), 1);
    assert_eq!(bats(&t), 1, "{}", t.dump_log());
}

#[test]
fn selvalas_stampedes_free_vote_cards_enter_together() {
    // "You may put a permanent card from your hand onto the battlefield for each free vote."
    cr!("608.2f", "603.6a");
    interp!("tempt-with-discoverys-extra-lands-in-one-search");
    ruling!(
        "Selvala's Stampede",
        "followed by the permanent cards put onto the battlefield from your hand for the free votes"
    );
    let mut t = TestGame::new(3);
    let bears = t.hand(P0, "Grizzly Bears");
    let warden = t.hand(P0, "Soul Warden");
    t.answer_choose(P0, &[Entity::Object(bears), Entity::Object(warden)]);
    cast_council(&mut t, "Selvala's Stampede", 6, 1);
    assert_eq!(t.named_on_battlefield("Grizzly Bears").len(), 1);
    assert_eq!(t.named_on_battlefield("Soul Warden").len(), 1);
    // Soul Warden, chosen after the Bears, sees them enter with it.
    assert_eq!(t.life(P0), 21, "{}", t.dump_log());
}
