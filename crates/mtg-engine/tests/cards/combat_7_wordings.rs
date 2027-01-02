//! cards7-combat: texts no card has, close to the wordings of
//! `oracle/patterns/combat_7.rs` and the grammar extended with it: each is read as the
//! rules of English and CR 608.2c say, or refused.

use super::combat2_common::{declare, legal_attack};
use mtg_engine::card::Layout;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::object::{Characteristics, Zone};
use mtg_engine::oracle::{compile, CompileContext};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

fn compiled(name: &str, type_line: &str, pt: Option<(i32, i32)>, text: &str) -> Compiled {
    let tl = TypeLine::parse(type_line);
    let p = pt.map(|x| x.0.to_string());
    let tt = pt.map(|x| x.1.to_string());
    let c = compile(
        text,
        &CompileContext {
            card_name: name,
            full_name: name,
            type_line: &tl,
            layout: Layout::Normal,
            face_index: 0,
            keywords: &[],
            power: p.as_deref(),
            toughness: tt.as_deref(),
        },
    );
    Compiled {
        unsupported: c.unsupported.iter().map(|u| format!("{u:?}")).collect(),
        chars: Characteristics {
            name: name.into(),
            mana_cost: mtg_engine::mana::ManaCost::parse("{0}"),
            supertypes: tl.supertypes,
            card_types: tl.card_types,
            subtypes: tl.subtypes.into_iter().collect(),
            abilities: c.abilities,
            power: pt.map(|x| x.0),
            toughness: pt.map(|x| x.1),
            rules_text: text.into(),
            ..Default::default()
        },
    }
}

struct Compiled {
    unsupported: Vec<String>,
    chars: Characteristics,
}

/// A card no set has, compiled from its text; all of it must be understood.
pub fn custom_card(name: &str, type_line: &str, pt: Option<(i32, i32)>, text: &str) -> CardDef {
    let c = compiled(name, type_line, pt, text);
    assert!(c.unsupported.is_empty(), "{:?}", c.unsupported);
    CardDef::custom(c.chars)
}

/// Every text of `read` is understood, and none of `refused` is.
#[track_caller]
fn only(type_line: &str, read: &[&str], refused: &[&str]) {
    let pt = type_line.contains("Creature").then_some((1, 1));
    let mut wrong = Vec::new();
    for (texts, understood) in [(read, true), (refused, false)] {
        for text in texts {
            if compiled("Probe", type_line, pt, text)
                .unsupported
                .is_empty()
                != understood
            {
                wrong.push(format!("should be understood: {understood}: {text}"));
            }
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

fn pl(p: PlayerId) -> Entity {
    Entity::Player(p)
}

fn ob(id: ObjectId) -> Entity {
    Entity::Object(id)
}

/// Puts a creature with `text` onto the battlefield under P0's control, through a real
/// zone change; its abilities resolve.
fn enter(t: &mut TestGame, text: &str) -> ObjectId {
    let id = entering(t, text);
    t.resolve_all();
    t.g.current(id)
}

/// The same, with its abilities still on the stack.
fn entering(t: &mut TestGame, text: &str) -> ObjectId {
    let def = custom_card("Drill", "Creature — Human", Some((1, 1)), text);
    let id = t.custom(P0, def, Zone::Hand(P0));
    t.g.move_object(
        id,
        Zone::Battlefield,
        mtg_engine::events::MoveCause::Effect,
        Some(P0),
    );
    t.settle();
    t.g.current(id)
}

/// P0 casts an instant or sorcery with `text`, with `targets`, and it resolves.
fn casting(t: &mut TestGame, type_line: &str, text: &str, targets: &[Entity]) {
    let def = custom_card("Drill", type_line, None, text);
    let c = t.custom(P0, def, Zone::Hand(P0));
    for x in targets {
        t.answer_targets(P0, &[*x]);
    }
    t.cast(P0, c).go();
    t.resolve_all();
}

#[test]
fn reselecting_needs_the_attacking_creatures_the_text_targeted() {
    cr!("508.7");
    let choose = |what: &str, rest: &str| format!("Choose {what}. {rest}");
    let reselect =
        "For each of them, you may reselect which player or permanent that creature is attacking.";
    let read = [
        choose("up to three target attacking creatures", reselect),
        choose(
            "two target attacking creatures",
            &reselect.replace("of them", "of those creatures"),
        ),
    ];
    let refused = [
        // The rule is only about attacking creatures.
        choose("up to two target creatures", reselect),
        choose("up to two target blocking creatures", reselect),
        // Whose choice, and what is chosen, are part of the rule.
        choose(
            "up to two target attacking creatures",
            &reselect.replace("you may", "that creature's controller may"),
        ),
        choose(
            "up to two target attacking creatures",
            &reselect.replace("player or permanent", "player"),
        ),
        reselect.to_string(),
    ];
    let r: Vec<&str> = read.iter().map(String::as_str).collect();
    let n: Vec<&str> = refused.iter().map(String::as_str).collect();
    only("Instant", &r, &n);
}

#[test]
fn a_player_who_cant_attack_is_a_player_the_text_named() {
    cr!("508.1c", "611.2c", "608.2c");
    only(
        "Sorcery",
        &[
            "Target opponent draws a card. They can't attack this turn.",
            "Target player draws two cards. That player can't attack or block this turn.",
            "Target player discards a card. They can't block this turn.",
            "Target opponent draws a card. Creatures they control can't attack this turn.",
            "Target opponent draws a card for each creature you control. They can't attack this turn.",
            "Target opponent reveals their hand. They can't attack this turn.",
        ],
        &[
            // "They" could be what the player did something to.
            "Target opponent untaps all creatures they control. They can't attack this turn.",
            "Target opponent taps two creatures they control. They can't attack this turn.",
            "Target opponent sacrifices two creatures. They can't attack this turn.",
            // Nobody named, and durations the pattern doesn't know.
            "That player can't attack this turn.",
            "Target opponent draws a card. They can't attack you this turn and next turn.",
            "Target opponent draws a card. They can't attack alone this turn.",
        ],
    );
    // After a group of creatures, "they" is those creatures: only they can't attack.
    for group in ["creatures", "Bears"] {
        let mut t = TestGame::new(2);
        let bears = t.battlefield(P1, "Grizzly Bears");
        t.set_step(P1, Step::PrecombatMain);
        let text = format!("Tap all {group} target player controls. They can't attack this turn.");
        casting(&mut t, "Instant", &text, &[pl(P1)]);
        let late = t.battlefield(P1, "Raging Goblin");
        assert!(t.obj_now(bears).tapped);
        t.g.objects[bears.0 as usize].tapped = false;
        t.advance_to(P1, Step::BeginningOfCombat);
        assert!(!legal_attack(&mut t, &[(bears, pl(P0))]), "{text}");
        assert!(legal_attack(&mut t, &[(late, pl(P0))]), "{text}");
    }
}

#[test]
fn a_player_who_cant_attack_or_cant_block() {
    cr!("508.1c", "509.1b", "611.2c");
    // The rule binds a creature that comes to be controlled by that player later, and only
    // what it says.
    for (what, attack, block) in [
        ("attack", false, true),
        ("block", true, false),
        ("attack or block", false, false),
    ] {
        let text = format!("Target opponent draws a card. They can't {what} this turn.");
        let mut t = TestGame::new(2);
        t.set_step(P1, Step::PrecombatMain);
        casting(&mut t, "Instant", &text, &[pl(P1)]);
        let late = t.battlefield(P1, "Raging Goblin");
        t.advance_to(P1, Step::BeginningOfCombat);
        assert_eq!(
            legal_attack(&mut t, &[(late, pl(P0))]),
            attack,
            "{text} (attack)"
        );
        let mut t = TestGame::new(2);
        let bears = t.battlefield(P0, "Grizzly Bears");
        casting(&mut t, "Instant", &text, &[pl(P1)]);
        let late = t.battlefield(P1, "Raging Goblin");
        declare(&mut t, P0, &[(bears, pl(P1))]);
        assert_eq!(
            super::combat2_common::legal_blocks(&mut t, &[(late, bears)]),
            block,
            "{text} (block)"
        );
    }
}

#[test]
fn until_that_players_next_turn_reads_only_effects_on_that_player() {
    cr!("611.2a", "608.2c");
    only(
        "Instant",
        &[
            "Choose target opponent. Until that player's next turn, their life total can't change.",
            "Choose target opponent. Until that player's next turn, they gain hexproof.",
            "Choose target player. Until that player's next turn, their life total can't change and they gain protection from everything.",
        ],
        &[
            // Nobody named.
            "Until that player's next turn, they gain protection from everything.",
            // What they'd gain for that long isn't an effect on the player.
            "Choose target opponent. Until that player's next turn, they gain 3 life.",
            "Choose target opponent. Until that player's next turn, they gain control of target creature.",
            "Choose target opponent. Until that player's next turn, you gain protection from everything.",
        ],
    );
    // What else "they" do is done by that player, and what "you" do by you. Life lost after
    // the life total can't change isn't lost.
    const SAFE: &str = "they gain protection from everything";
    const FIXED: &str = "their life total can't change";
    for (first, second, hands, life) in [
        (SAFE, "draw a card", (0, 1), (20, 20)),
        (SAFE, "you draw a card", (1, 0), (20, 20)),
        (SAFE, "gain 3 life", (0, 0), (20, 23)),
        (SAFE, "lose 3 life", (0, 0), (20, 17)),
        (FIXED, "you gain 3 life", (0, 0), (23, 20)),
        (FIXED, "they lose 3 life", (0, 0), (20, 20)),
    ] {
        let mut t = TestGame::new(2);
        let text =
            format!("Choose target opponent. Until that player's next turn, {first} and {second}.");
        casting(&mut t, "Instant", &text, &[pl(P1)]);
        assert_eq!((t.hand_size(P0), t.hand_size(P1)), hands, "{text}");
        assert_eq!((t.life(P0), t.life(P1)), life, "{text}");
    }
}

#[test]
fn a_verb_after_and_is_the_players_the_sentence_is_about() {
    cr!("608.2c");
    // "They lose 2 life and draw a card": they draw. Where that isn't read ("for each
    // creature you control" counts yours, not those of the player who draws), it isn't
    // taken for an instruction to you.
    only(
        "Sorcery",
        &[
            "Target opponent draws a card. They lose 2 life and discard a card.",
            "Target opponent draws a card. They lose 2 life and you draw a card for each creature you control.",
        ],
        &[
            "Choose target opponent. Until that player's next turn, they gain protection from everything and draw a card for each creature you control.",
            "Choose target opponent. They gain 3 life and draw a card for each creature you control.",
            "Target opponent draws a card. They lose 2 life and draw a card for each creature you control.",
            "Target opponent draws a card. They lose 2 life, then draw a card for each creature you control.",
            "Target opponent sacrifices a creature. They lose 2 life and create a Treasure token for each creature you control.",
            "Target opponent may draw a card. If they do, they lose 2 life and draw a card for each creature you control.",
        ],
    );
    for (second, hands) in [("draw a card", (0, 1)), ("you draw a card", (1, 0))] {
        let mut t = TestGame::new(2);
        let text = format!("Target opponent gains 2 life. They lose 3 life and {second}.");
        casting(&mut t, "Sorcery", &text, &[pl(P1)]);
        assert_eq!((t.hand_size(P0), t.hand_size(P1)), hands, "{text}");
        assert_eq!((t.life(P0), t.life(P1)), (20, 19), "{text}");
    }
}

#[test]
fn a_duration_said_first_is_the_whole_sentences() {
    cr!("611.2a");
    // Not read with the second effect lasting for the rest of the game.
    only(
        "Instant",
        &[
            "Until end of turn, target creature you control gets +1/+1 and gains trample.",
            "Until your next turn, you gain protection from everything and your life total can't change.",
        ],
        &[
            "Until end of turn, target creature gains hexproof and you gain hexproof.",
            "Until end of turn, you gain hexproof and gain control of target creature.",
            "Until your next turn, draw a card and your life total can't change.",
            "Until your next turn, creatures you control gain vigilance and you gain protection from everything.",
        ],
    );
}

#[test]
fn a_life_total_that_cant_change_for_a_while() {
    cr!("119.7", "119.8", "611.2a", "514.2");
    // Whose, and for how many turns (P0's, P1's, P0's next).
    for (text, whose, turns) in [
        ("Your life total can't change this turn.", P0, 1),
        ("This turn, your life total can't change.", P0, 1),
        ("Until end of turn, your life total can't change.", P0, 1),
        ("Your life total can't change until your next turn.", P0, 2),
        (
            "Until your next turn, you gain protection from everything and your life total can't change.",
            P0,
            2,
        ),
        (
            "Choose target opponent. Their life total can't change this turn.",
            P1,
            1,
        ),
        (
            "Choose target opponent. Until end of turn, their life total can't change.",
            P1,
            1,
        ),
        (
            "Target opponent draws a card. That player's life total can't change this turn.",
            P1,
            1,
        ),
    ] {
        let mut t = TestGame::new(2);
        let targets: &[Entity] = if whose == P1 { &[pl(P1)] } else { &[] };
        casting(&mut t, "Instant", text, targets);
        for turn in 1..=3 {
            if turn > 1 {
                t.advance_to(if turn == 2 { P1 } else { P0 }, Step::Upkeep);
            }
            for p in [P0, P1] {
                let changes = p != whose || turn > turns;
                t.g.gain_life(p, 3);
                assert_eq!(t.life(p), 20 + 3 * i32::from(changes), "{text} {turn} {p}");
                t.g.lose_life(p, 3);
                assert_eq!(t.life(p), 20, "{text} {turn} {p}");
            }
        }
    }
    // Nobody named, or a duration that isn't a player's to count.
    only(
        "Instant",
        &[],
        &[
            "Their life total can't change this turn.",
            "Choose target opponent. Their life total can't change until your next turn.",
            "Choose target opponent. Their life total can't change.",
        ],
    );
}

#[test]
fn a_grant_while_it_has_a_counter_keeps_the_words_of_the_ability() {
    cr!("611.2b", "113.10");
    // "Is" and "and has" inside the quotes are the granted ability's own words.
    let grant = |what: &str| {
        format!("When this creature enters, put an odor counter on target creature. {what} for as long as it has an odor counter on it.")
    };
    const ATTACKING: &str =
        "\"As long as this creature is attacking, it gets +1/+1 and has first strike\"";
    let read = [
        grant(&format!("It has {ATTACKING}")),
        grant(&format!("That creature gets +1/+1 and has {ATTACKING}")),
        grant(&format!(
            "It's a Zombie in addition to its other types and has {ATTACKING}"
        )),
        grant("It has \"At the beginning of your upkeep, if this creature is tapped, you lose 2 life\""),
    ];
    let refused = [
        // Another object's counter.
        "When this creature enters, put an odor counter on target creature. It has \"At the beginning of your upkeep, you lose 2 life\" for as long as this creature has an odor counter on it.".to_string(),
    ];
    let r: Vec<&str> = read.iter().map(String::as_str).collect();
    let n: Vec<&str> = refused.iter().map(String::as_str).collect();
    only("Creature — Human", &r, &n);
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.answer_targets(P0, &[ob(bears)]);
    enter(&mut t, &read[0]);
    assert_eq!(t.counters(bears, "odor"), 1);
    let first_strike = |t: &TestGame| {
        t.obj_now(bears)
            .has_keyword(keywords::KeywordKind::FirstStrike)
    };
    assert_eq!((t.pt(bears), first_strike(&t)), ((2, 2), false));
    declare(&mut t, P0, &[(bears, pl(P1))]);
    assert_eq!((t.pt(bears), first_strike(&t)), ((3, 3), true));
    t.g.remove_counters(ob(bears), "odor", 1);
    t.settle();
    assert_eq!((t.pt(bears), first_strike(&t)), ((2, 2), false));
}

#[test]
fn only_auras_can_be_attached_to_a_player() {
    cr!("701.3a", "701.3b", "303.4", "301.5");
    only(
        "Sorcery",
        &[
            "For each Aura attached to you, attach it to an opponent of your choice.",
            "For each Aura attached to you, attach it to a player of your choice.",
            "For each Curse Aura attached to you, attach it to an opponent of your choice.",
        ],
        &[
            "For each Equipment you control, attach it to an opponent of your choice.",
            "For each enchantment you control, attach it to an opponent of your choice.",
            "For each Aura attached to you, attach it to an opponent of their choice.",
            "For each Aura attached to you, attach it to an opponent of your choice at random.",
        ],
    );
    // "A player of your choice" can be you: then it doesn't move.
    let text = "For each Aura attached to you, attach it to a player of your choice.";
    let def = custom_card("Drill", "Sorcery", None, text);
    assert!(mtg_engine::oracle::render::compare::check_card(&def).pass);
    for to in [P0, P1, P2] {
        let mut t = TestGame::new(3);
        let aura = t.battlefield(P1, "Curse of Leeches");
        t.g.attach(aura, pl(P0));
        t.settle();
        let before = t.offered().len();
        t.answer_choose(P0, &[pl(to)]);
        casting(&mut t, "Sorcery", text, &[]);
        assert_eq!(t.obj_now(aura).attached_to, Some(pl(to)));
        let offered: Vec<_> = t.offered()[before..]
            .iter()
            .filter_map(|(p, d)| match d {
                Decision::ChooseEntities { candidates, .. } => Some((*p, candidates.clone())),
                _ => None,
            })
            .collect();
        assert_eq!(offered, vec![(P0, vec![pl(P0), pl(P1), pl(P2)])]);
    }
}

#[test]
fn two_chosen_creatures_may_fight() {
    cr!("701.14a", "603.7a");
    let on = |s: &str| format!("When this creature enters, {s}");
    let read = [
        on("choose target creature you control and target creature an opponent controls. You may have the chosen creatures fight each other."),
        on("choose another target creature you control and target creature an opponent controls. Those creatures fight each other. Whenever a creature that fought this way dies this turn, you gain 1 life."),
        on("it fights target creature an opponent controls. When a creature that fought this way dies this turn, draw a card."),
    ];
    let refused = [
        // One creature can't "fight each other".
        on("choose target creature. You may have the chosen creature fight each other."),
        // Two chosen, and one unknown referent.
        on("choose target creature you control and target creature an opponent controls. You may have the chosen artifacts fight each other."),
    ];
    let r: Vec<&str> = read.iter().map(String::as_str).collect();
    let n: Vec<&str> = refused.iter().map(String::as_str).collect();
    only("Creature — Human", &r, &n);
}

#[test]
fn whether_it_is_a_combat_or_main_phase_is_checked_as_the_text_is_carried_out() {
    cr!("608.2c", "505.1", "506.1");
    let text = "If it's a combat phase, draw a card. If it's a main phase, you gain 2 life.";
    for (step, cards, life) in [
        (Step::Upkeep, 0, 20),
        (Step::PrecombatMain, 0, 22),
        (Step::BeginningOfCombat, 1, 20),
        (Step::EndOfCombat, 1, 20),
        (Step::PostcombatMain, 0, 22),
        (Step::End, 0, 20),
    ] {
        for turn in [P0, P1] {
            let mut t = TestGame::new(2);
            let c = t.custom(
                P0,
                custom_card("Drill", "Instant", None, text),
                Zone::Hand(P0),
            );
            t.set_step(turn, step);
            t.cast(P0, c).go();
            t.resolve_all();
            assert_eq!((t.hand_size(P0), t.life(P0)), (cards, life), "{step:?}");
        }
    }
}

#[test]
fn it_after_creating_or_conjuring_a_named_card_is_that_permanent() {
    cr!("608.2c", "111.11", "603.7");
    // A counter on the token, not on the source.
    let mut t = TestGame::new(2);
    let me = enter(
        &mut t,
        "When this creature enters, create a Grizzly Bears token. Put a +1/+1 counter on it.",
    );
    let bears = t.named_on_battlefield("Grizzly Bears");
    assert_eq!(bears.len(), 1);
    assert_eq!(t.counters(bears[0], "+1/+1"), 1);
    assert_eq!(t.counters(me, "+1/+1"), 0);
    // "Sacrifice it at the beginning of the next end step."
    let mut t = TestGame::new(2);
    let me = enter(
        &mut t,
        "When this creature enters, create a Grizzly Bears token. It gains haste until end of turn. Sacrifice it at the beginning of the next end step.",
    );
    let bears = t.named_on_battlefield("Grizzly Bears")[0];
    assert!(t.obj_now(bears).has_keyword(keywords::KeywordKind::Haste));
    assert!(!t.obj_now(me).has_keyword(keywords::KeywordKind::Haste));
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert!(!t.on_battlefield(bears) && t.on_battlefield(me));
    // Conjured (digital only, but the same sentence).
    let mut t = TestGame::new(2);
    let me = enter(
        &mut t,
        "When this creature enters, conjure a card named Grizzly Bears onto the battlefield. It gains haste until end of turn.",
    );
    let bears = t.named_on_battlefield("Grizzly Bears")[0];
    assert!(t.obj_now(bears).has_keyword(keywords::KeywordKind::Haste));
    assert!(!t.obj_now(me).has_keyword(keywords::KeywordKind::Haste));
}

#[test]
fn a_named_token_created_by_another_player_and_goaded_by_you() {
    cr!("701.15a", "608.2c");
    let mut t = TestGame::new(3);
    t.answer_targets(P0, &[pl(P2)]);
    let me = enter(
        &mut t,
        "When this creature enters, target opponent creates a tapped Grizzly Bears token. It's goaded for the rest of the game.",
    );
    let bears = t.named_on_battlefield("Grizzly Bears")[0];
    assert_eq!(t.obj_now(bears).controller, P2);
    assert_eq!(t.g.goaders(bears), vec![P0]);
    assert!(t.g.goaders(me).is_empty());
}

#[test]
fn that_card_after_sacrificing_one_as_a_cost_is_the_sacrificed_card() {
    cr!("400.7j", "608.2c", "118.1");
    only(
        "Creature — Human",
        &[
            "{4}, Sacrifice another creature: Return that card to its owner's hand.",
            "{4}, Sacrifice another creature: Exile that card.",
            "{T}, Pay 2 life, Sacrifice a creature: Return that card to its owner's hand.",
            "{4}, Sacrifice another creature: Return the sacrificed card to the battlefield under its owner's control at the beginning of the next end step.",
            "Sacrifice another creature: Return the sacrificed card to its owner's hand and draw a card.",
        ],
        &[
            // Two cards, or a card the effect itself names.
            "{4}, Sacrifice two creatures: Return that card to its owner's hand.",
            "{4}, Sacrifice X creatures: Return the sacrificed card to its owner's hand.",
            "{4}, Discard a card: Return that card to the battlefield under its owner's control.",
            "Sacrifice a creature, Discard a card: Return that card to its owner's hand.",
            "Sacrifice a creature: You may cast that card.",
        ],
    );
    let mut t = TestGame::new(2);
    let def = custom_card(
        "Drill",
        "Creature — Human",
        Some((1, 1)),
        "Sacrifice another creature: Return that card to its owner's hand.",
    );
    let me = t.custom(P0, def, Zone::Battlefield);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let giant = t.battlefield(P0, "Hill Giant");
    t.answer(
        P0,
        DecisionKind::Entities,
        Answer::Entities(vec![ob(bears)]),
    );
    t.activate(P0, me, 0, &[]).unwrap();
    t.resolve_all();
    assert!(t.on_battlefield(me) && t.on_battlefield(giant));
    assert_eq!(t.zone(bears), Zone::Hand(P0));
    // The effect names a card of its own: "that card" is that one.
    let mut t = TestGame::new(2);
    let def = custom_card(
        "Drill",
        "Creature — Human",
        Some((1, 1)),
        "Sacrifice another creature: Choose target creature card in your graveyard. Return that card to your hand.",
    );
    let me = t.custom(P0, def, Zone::Battlefield);
    t.battlefield(P0, "Grizzly Bears");
    let giant = t.graveyard(P0, "Hill Giant");
    t.activate(P0, me, 0, &[ob(giant)]).unwrap();
    t.resolve_all();
    assert_eq!((t.hand_size(P0), t.in_hand(P0, "Hill Giant")), (1, true));
    // Costs that move another card: "the sacrificed card" is still that one, and "that
    // card" the card the cost named last.
    for (cost, what, returned) in [
        ("Discard a card", "the sacrificed card", "Grizzly Bears"),
        (
            "Exile a card from your graveyard",
            "that card",
            "Hill Giant",
        ),
    ] {
        let mut t = TestGame::new(2);
        let text =
            format!("Sacrifice another creature, {cost}: Return {what} to its owner's hand.");
        let def = custom_card("Drill", "Creature — Human", Some((1, 1)), &text);
        let me = t.custom(P0, def, Zone::Battlefield);
        t.battlefield(P0, "Grizzly Bears");
        if cost.starts_with("Discard") {
            t.hand(P0, "Hill Giant");
        } else {
            t.graveyard(P0, "Hill Giant");
        }
        t.activate(P0, me, 0, &[]).unwrap();
        t.resolve_all();
        assert_eq!(t.hand_size(P0), 1, "{text}");
        assert!(t.in_hand(P0, returned), "{text}");
        assert!(t.on_battlefield(me), "{text}");
    }
}

#[test]
fn a_restriction_for_as_long_as_you_control_the_source() {
    cr!("611.2b", "701.15a");
    only(
        "Creature — Human",
        &[
            "When this creature enters, target creature an opponent controls is goaded for as long as you control this creature.",
            "When this creature enters, choose target creature. This creature and that creature are goaded for the rest of the game.",
        ],
        &[
            "When this creature enters, choose target creature. This creature and that player are goaded for the rest of the game.",
            "When this creature enters, choose target creature. This creature and that creature are goaded for as long as you're the monarch.",
        ],
    );
}

#[test]
fn phasing_out_with_a_target() {
    cr!("702.26a", "608.2b");
    only(
        "Creature — Human",
        &[
            "When this creature enters, it and target creature you control phase out.",
            "{2}: This creature and up to one target creature you control phase out.",
        ],
        &["When this creature enters, it and target player phase out."],
    );
    // With its only target gone the ability doesn't resolve, and the source stays too.
    for gone in [false, true] {
        let mut t = TestGame::new(2);
        let bears = t.battlefield(P0, "Grizzly Bears");
        t.answer_targets(P0, &[ob(bears)]);
        let me = entering(
            &mut t,
            "When this creature enters, it and target creature you control phase out.",
        );
        assert_eq!(t.stack_len(), 1);
        if gone {
            t.g.destroy(bears, None);
        }
        t.resolve_all();
        assert_eq!(t.obj_now(me).phased_out, !gone);
        assert_eq!(t.on_battlefield(bears), !gone);
        assert_eq!(t.obj_now(bears).phased_out, !gone);
    }
}

#[test]
fn aura_curse_tokens_and_life_loss_of_the_enchanted_player() {
    cr!("303.4", "614.1a", "111.3");
    only(
        "Creature — Human",
        &[
            "When this creature dies, create a black Aura Curse enchantment token named Doom attached to target opponent. The token has enchant player.",
        ],
        &[
            // Not an Aura: it can't be attached.
            "When this creature dies, create a black Curse enchantment token named Doom attached to target opponent. The token has enchant player.",
        ],
    );
    only(
        "Enchantment — Aura Curse",
        &[
            "Enchant player\nIf enchanted player would lose life, they lose twice that much life instead.",
            "Enchant player\nIf enchanted player would gain life, they gain twice that much life instead.",
        ],
        &["Enchant player\nIf enchanted creature would lose life, they lose twice that much life instead."],
    );
}

/// `def` round-trips, and no longer does with the first `from` of its compiled abilities
/// replaced by `to`.
fn changed_form_reads_differently(def: &CardDef, from: &str, to: &str) {
    let name = &def.name;
    let passes = |d: &CardDef| mtg_engine::oracle::render::compare::check_card(d).pass;
    assert!(passes(def), "{name}");
    let all: Vec<_> = def.faces[0].chars.abilities.iter().cloned().collect();
    let json = serde_json::to_value(&all).unwrap().to_string();
    assert!(json.contains(from), "{name}: {from} in {json}");
    let json = json.replacen(from, to, 1);
    let all: Vec<mtg_engine::ability::Ability> = serde_json::from_str(&json).unwrap();
    let mut changed = def.clone();
    changed.faces[0].chars.abilities = all.into_iter().collect();
    assert!(!passes(&changed), "{name}: {from} -> {to}");
}

#[test]
fn the_cards_words_are_said_only_for_the_cards_compiled_form() {
    cr!("608.2c");
    // Each card's compiled abilities render to its own text; with one part changed, they
    // don't (`oracle/render/combat_7.rs`).
    for (name, from, to) in [
        (
            "Teferi's Reproach",
            r#""CantGainLife":"You""#,
            r#""CantLoseLife":"You""#,
        ),
        ("Teferi's Reproach", "UntilYourNextTurn", "EndOfTurn"),
        (
            "Tuvok, Chief Tactical Officer",
            r#""max":{"Const":2}"#,
            r#""max":{"Const":1}"#,
        ),
        ("Peace in Our Time", "CantAttack", "CantBlock"),
        (
            "Peace in Our Time",
            r#""who":"TriggerPlayer""#,
            r#""who":"You""#,
        ),
        (
            "Merciful Mandate",
            r#""Phase":"Combat""#,
            r#""Phase":"MainPhase""#,
        ),
        ("T'Pring, Never Parted", r#"{"Var":14610}"#, r#"{"Var":1}"#),
        (
            "Kang, Suspicious Captain",
            "WhileYouControlSource",
            "Permanent",
        ),
        (
            "Balefang the Unslayable",
            r#"{"Goaded":{"In":{"Var":1}}}"#,
            r#"{"Goaded":{"In":"This"}}"#,
        ),
        (
            "Selenia, the Cursed Heart",
            r#"{"LoseLife":{"Ref""#,
            r#"{"GainLife":{"Ref""#,
        ),
        (
            "Olinda the Oblivious",
            r#"{"WhileAffectedHasCounter":"odor"}"#,
            r#"{"WhileAffectedHasCounter":"smell"}"#,
        ),
        (
            "U.S.S. Defiant, Mirror Migrant",
            r#"{"Union":["This",{"Target":0}]}"#,
            r#"{"Target":0}"#,
        ),
        (
            "The Guardian of Forever",
            r#"{"OwnerOf":{"Var":9}}"#,
            r#""You""#,
        ),
        ("The Guardian of Forever", r#""End""#, r#""Upkeep""#),
        (
            "The Unluckiest Planeswalker",
            "attach each to a player:opponent",
            "attach each to a player:player",
        ),
    ] {
        changed_form_reads_differently(&mtg_engine::card::card(name), from, to);
    }
    // The Unluckiest Planeswalker's last ability on its own.
    let def = custom_card(
        "Unlucky Drill",
        "Legendary Planeswalker",
        None,
        "−3: Discard your hand, then draw cards equal to twice the number of Auras you control. For each Aura attached to you, attach it to an opponent of your choice.",
    );
    for (from, to) in [
        (
            "attach each to a player:opponent",
            "attach each to a player:player",
        ),
        (
            r#"{"AttachedToAnyOf":{"Players":"You"}}"#,
            r#"{"AttachedToAnyOf":{"Players":"EachOpponent"}}"#,
        ),
        (
            r#"{"Subtype":"Aura"},{"AttachedToAnyOf""#,
            r#"{"Subtype":"Curse"},{"AttachedToAnyOf""#,
        ),
        (r#"{"Const":2},{"Count""#, r#"{"Const":3},{"Count""#),
        (
            r#""DiscardHand":{"who":"You"}"#,
            r#""DiscardHand":{"who":"EachOpponent"}"#,
        ),
    ] {
        changed_form_reads_differently(&def, from, to);
    }
}
