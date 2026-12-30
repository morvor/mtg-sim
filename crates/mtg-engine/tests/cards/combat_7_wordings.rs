//! cards7-combat: texts no card has, close to the wordings of
//! `oracle/patterns/combat_7.rs` and the grammar extended with it: each is read as the
//! rules of English and CR 608.2c say, or refused.

use super::combat2_common::{declare, legal_attack};
use mtg_engine::card::Layout;
use mtg_engine::decision::Answer;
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
    let def = custom_card("Drill", "Creature — Human", Some((1, 1)), text);
    let id = t.custom(P0, def, Zone::Hand(P0));
    t.g.move_object(
        id,
        Zone::Battlefield,
        mtg_engine::events::MoveCause::Effect,
        Some(P0),
    );
    t.settle();
    t.resolve_all();
    t.g.current(id)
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
        ],
        &[
            // Nobody named, and durations the pattern doesn't know.
            "That player can't attack this turn.",
            "Target opponent draws a card. They can't attack you this turn and next turn.",
            "Target opponent draws a card. They can't attack alone this turn.",
        ],
    );
    // After a group of creatures, "they" is those creatures: only they can't attack.
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P1, "Grizzly Bears");
    let def = custom_card(
        "Drill",
        "Instant",
        None,
        "Tap all creatures target player controls. They can't attack this turn.",
    );
    t.set_step(P1, Step::PrecombatMain);
    let c = t.custom(P0, def, Zone::Hand(P0));
    t.cast(P0, c).target(pl(P1)).go();
    t.resolve_all();
    let late = t.battlefield(P1, "Raging Goblin");
    t.g.objects[bears.0 as usize].tapped = false;
    t.advance_to(P1, Step::BeginningOfCombat);
    assert!(!legal_attack(&mut t, &[(bears, pl(P0))]));
    assert!(legal_attack(&mut t, &[(late, pl(P0))]));
}

#[test]
fn a_player_who_cant_block() {
    cr!("509.1b", "611.2c");
    // The rule binds a creature that comes to be controlled by that player later.
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let def = custom_card(
        "Drill",
        "Sorcery",
        None,
        "Target opponent draws a card. They can't block this turn.",
    );
    let c = t.custom(P0, def, Zone::Hand(P0));
    t.cast(P0, c).target(pl(P1)).go();
    t.resolve_all();
    let late = t.battlefield(P1, "Grizzly Bears");
    declare(&mut t, P0, &[(bears, pl(P1))]);
    assert!(!super::combat2_common::legal_blocks(
        &mut t,
        &[(late, bears)]
    ));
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
    // What else "they" do is done by that player.
    let mut t = TestGame::new(2);
    let def = custom_card(
        "Drill",
        "Instant",
        None,
        "Choose target opponent. Until that player's next turn, they gain protection from everything and draw a card.",
    );
    let c = t.custom(P0, def, Zone::Hand(P0));
    t.cast(P0, c).target(pl(P1)).go();
    t.resolve_all();
    assert_eq!((t.hand_size(P0), t.hand_size(P1)), (0, 1));
}

#[test]
fn only_auras_can_be_attached_to_a_player() {
    cr!("701.3b", "303.4", "301.5", "115.10a");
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
        ],
        &[
            // Two cards, or a card the effect itself names.
            "{4}, Sacrifice two creatures: Return that card to its owner's hand.",
            "{4}, Discard a card: Return that card to the battlefield under its owner's control.",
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
    // One target gone, no other: the source stays (the whole ability doesn't resolve).
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.answer_targets(P0, &[ob(bears)]);
    let me = enter(
        &mut t,
        "When this creature enters, it and target creature you control phase out.",
    );
    assert!(t.obj_now(me).phased_out && t.obj_now(bears).phased_out);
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
    ] {
        let mut def = (*mtg_engine::card::card(name)).clone();
        assert!(
            mtg_engine::oracle::render::compare::check_card(&def).pass,
            "{name}"
        );
        let all: Vec<_> = def.faces[0].chars.abilities.iter().cloned().collect();
        let json = serde_json::to_value(&all).unwrap().to_string();
        assert!(json.contains(from), "{name}: {from} in {json}");
        let json = json.replacen(from, to, 1);
        let all: Vec<mtg_engine::ability::Ability> = serde_json::from_str(&json).unwrap();
        def.faces[0].chars.abilities = all.into_iter().collect();
        assert!(
            !mtg_engine::oracle::render::compare::check_card(&def).pass,
            "{name}: {from} -> {to}"
        );
    }
}
