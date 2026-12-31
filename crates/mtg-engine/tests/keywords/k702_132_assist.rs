//! CR 702.132 Assist.

use crate::common_k702_125_139::*;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::game::GameConfig;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::*;

fn untapped(t: &TestGame, ids: &[ObjectId]) -> usize {
    ids.iter().filter(|id| !t.obj_now(**id).tapped).count()
}

#[test]
fn another_player_may_pay_generic_mana_of_a_spell_with_assist() {
    cr!("702.132", "702.132a");
    assert_supported_card("Bring Down");
    ruling!(
        "Huddle Up",
        "Targets are chosen for that spell before you choose another player to help you pay for it and before that player has committed any mana to doing so."
    );
    let mut t = TestGame::new(2);
    // Bring Down: {3}{W} sorcery, assist, "Destroy target creature with power 4 or
    // greater."
    let mine = t.lands(P0, "Plains", 1);
    let theirs = t.lands(P1, "Forest", 3);
    let wurm = t.battlefield(P1, "Craw Wurm");
    let bd = t.hand(P0, "Bring Down");
    t.answer_choose(P0, &[Entity::Player(P1)]);
    t.answer(P1, DecisionKind::Number, Answer::Number(3));
    t.cast(P0, bd).target(Entity::Object(wurm)).go();
    assert_eq!(untapped(&t, &mine), 0);
    assert_eq!(untapped(&t, &theirs), 0);
    t.resolve_all();
    assert!(!t.on_battlefield(wurm));
    // The assisting player chose how much to pay after the targets were chosen.
    let asked: Vec<&str> = t
        .asked()
        .iter()
        .filter_map(|(_, d)| match d {
            Decision::ChooseTargets { .. } => Some("targets"),
            Decision::ChooseEntities { prompt, .. } if prompt.contains("assist") => Some("assist"),
            Decision::ChooseNumber { prompt, .. } if prompt.starts_with("Assist") => Some("amount"),
            _ => None,
        })
        .collect();
    assert_eq!(asked, vec!["targets", "assist", "amount"]);
}

#[test]
fn the_assisting_player_may_pay_any_amount_of_the_generic_mana_only() {
    cr!("702.132a");
    ruling!(
        "Huddle Up",
        "Only the generic mana portion of a spell’s cost can be paid with assist."
    );
    let mut t = TestGame::new(2);
    let mine = t.lands(P0, "Plains", 3);
    let theirs = t.lands(P1, "Plains", 5);
    let wurm = t.battlefield(P1, "Craw Wurm");
    let bd = t.hand(P0, "Bring Down");
    t.answer_choose(P0, &[Entity::Player(P1)]);
    t.answer(P1, DecisionKind::Number, Answer::Number(1));
    t.cast(P0, bd).target(Entity::Object(wurm)).go();
    // P1 paid {1}; P0 paid {2}{W}.
    assert_eq!(untapped(&t, &mine), 0);
    assert_eq!(untapped(&t, &theirs), 4);
    // P1 could have paid at most the three generic mana.
    let max: Vec<i64> = t
        .asked()
        .iter()
        .filter_map(|(p, d)| match d {
            Decision::ChooseNumber { max, .. } if *p == P1 => Some(*max),
            _ => None,
        })
        .collect();
    assert_eq!(max, vec![3]);
}

#[test]
fn the_caster_may_choose_no_one() {
    cr!("702.132a");
    let mut t = TestGame::new(2);
    let mine = t.lands(P0, "Plains", 4);
    let theirs = t.lands(P1, "Plains", 3);
    let wurm = t.battlefield(P1, "Craw Wurm");
    let bd = t.hand(P0, "Bring Down");
    t.answer_choose(P0, &[]);
    t.cast(P0, bd).target(Entity::Object(wurm)).go();
    assert_eq!(untapped(&t, &mine), 0);
    assert_eq!(untapped(&t, &theirs), 3);
}

/// Without mana the chosen player has nothing to decide, and the caster pays it all.
#[test]
fn a_player_without_mana_isnt_asked_how_much_to_pay() {
    cr!("702.132a");
    interp!("questions-only-for-a-choice");
    for mana in [0, 1] {
        let mut t = TestGame::new(2);
        let mine = t.lands(P0, "Plains", 4);
        t.lands(P1, "Plains", mana);
        let wurm = t.battlefield(P1, "Craw Wurm");
        let bd = t.hand(P0, "Bring Down");
        t.answer_choose(P0, &[Entity::Player(P1)]);
        let from = t.asked().len();
        t.cast(P0, bd).target(Entity::Object(wurm)).go();
        let asked = t.asked()[from..].iter().filter(|(p, _)| *p == P1).count();
        assert_eq!(asked, mana);
        assert_eq!(untapped(&t, &mine), 0);
    }
}

#[test]
fn assist_pays_part_of_x_and_cost_changes() {
    cr!("702.132a");
    ruling!(
        "Gang Up",
        "If an effect changes the cost of the spell, the amount that player may pay will be more or less than the amount in the spell’s reminder text."
    );
    assert_supported_card("Gang Up");
    let mut t = TestGame::new(2);
    // Gang Up: {X}{B} instant, assist, "Destroy target creature with power X or less."
    t.lands(P0, "Swamp", 1);
    t.lands(P1, "Swamp", 3);
    let giant = t.battlefield(P1, "Hill Giant");
    let gu = t.hand(P0, "Gang Up");
    t.answer(P0, DecisionKind::X, Answer::Number(3));
    t.answer_choose(P0, &[Entity::Player(P1)]);
    t.answer(P1, DecisionKind::Number, Answer::Number(3));
    t.cast(P0, gu).target(Entity::Object(giant)).go();
    t.resolve_all();
    assert!(!t.on_battlefield(giant));
    // Thalia, Guardian of Thraben makes Bring Down ({3}{W}) cost {4}{W}: the other player
    // may pay four generic mana, more than the reminder text's three.
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Thalia, Guardian of Thraben");
    let mine = t.lands(P0, "Plains", 1);
    let theirs = t.lands(P1, "Plains", 5);
    let wurm = t.battlefield(P1, "Craw Wurm");
    let bd = t.hand(P0, "Bring Down");
    t.answer_choose(P0, &[Entity::Player(P1)]);
    t.answer(P1, DecisionKind::Number, Answer::Number(4));
    t.cast(P0, bd).target(Entity::Object(wurm)).go();
    assert_eq!(untapped(&t, &mine), 0);
    assert_eq!(untapped(&t, &theirs), 1);
    let max: Vec<i64> = t
        .asked()
        .iter()
        .filter_map(|(p, d)| match d {
            Decision::ChooseNumber { max, .. } if *p == P1 => Some(*max),
            _ => None,
        })
        .collect();
    assert_eq!(max, vec![4]);
    t.resolve_all();
    assert!(!t.on_battlefield(wurm));
}

#[test]
fn mana_the_other_player_pays_is_spent_to_cast_the_spell() {
    cr!("702.132a");
    let mut def = custom_card(
        "Assisted Hatchling",
        "Creature — Hydra",
        Some((0, 0)),
        "Assist\nThis creature enters with a +1/+1 counter on it for each mana spent to cast it.",
    );
    def.faces[0].chars.mana_cost = mtg_engine::mana::ManaCost::parse("{3}{G}");
    let mut t = TestGame::new(2);
    t.lands(P0, "Forest", 1);
    t.lands(P1, "Forest", 3);
    let c = t.custom(P0, def, mtg_engine::object::Zone::Hand(P0));
    t.answer_choose(P0, &[Entity::Player(P1)]);
    t.answer(P1, DecisionKind::Number, Answer::Number(3));
    t.cast(P0, c).go();
    t.resolve_all();
    // {G} from P0 and {3} from P1.
    assert!(t.on_battlefield(c));
    assert_eq!(t.pt(c), (4, 4));
}

#[test]
fn a_teammate_helps_by_default_and_counts_for_castability() {
    cr!("702.132a");
    assert_supported_card("Charging Binox");
    let mut t = TestGame::with_config(
        4,
        GameConfig {
            teams: Some(vec![0, 1, 0, 1]),
            ..Default::default()
        },
    );
    // Charging Binox: {7}{G} 7/7 trample, assist.
    t.lands(P0, "Forest", 1);
    let theirs = t.lands(P2, "Forest", 7);
    let binox = t.hand(P0, "Charging Binox");
    assert!(castable(&mut t, P0, binox, CastMethod::Normal));
    t.cast(P0, binox).go();
    assert_eq!(untapped(&t, &theirs), 0);
    t.resolve_all();
    assert!(t.on_battlefield(binox));
    assert_eq!(t.obj_now(binox).controller, P0);
    // Without the teammate's mana, it couldn't be cast.
    let mut t = TestGame::new(2);
    t.lands(P0, "Forest", 1);
    let binox = t.hand(P0, "Charging Binox");
    assert!(!castable(&mut t, P0, binox, CastMethod::Normal));
}

#[test]
fn an_opponent_may_help_so_the_spell_can_be_cast() {
    // "you may choose another player. That player has a chance to activate mana abilities.
    // Once that player chooses not to activate any more mana abilities, you have a chance to
    // activate mana abilities. Before you begin to pay the total cost of the spell, the player
    // you chose may pay for any amount of the generic mana in the spell's total cost."
    cr!("702.132a", "601.2h", "734.1");
    interp!("castability-is-optimistic");
    for helps in [true, false] {
        let mut t = TestGame::new(2);
        let mine = t.lands(P0, "Forest", 1);
        let theirs = t.lands(P1, "Mountain", 7);
        let binox = t.hand(P0, "Charging Binox");
        assert!(castable(&mut t, P0, binox, CastMethod::Normal));
        t.answer_choose(P0, &[Entity::Player(P1)]);
        t.answer(
            P1,
            DecisionKind::Number,
            Answer::Number(if helps { 7 } else { 0 }),
        );
        let cast = t.cast(P0, binox).try_go();
        assert_eq!(cast.is_ok(), helps);
        // If the opponent doesn't, the casting is reversed.
        assert_eq!(untapped(&t, &mine), usize::from(!helps));
        assert_eq!(untapped(&t, &theirs), if helps { 0 } else { 7 });
        assert_eq!(t.in_hand(P0, "Charging Binox"), !helps);
    }
}

/// By default no opponent pays, so the X chosen by default is the greatest the spell's
/// controller can pay for alone, though greater ones are offered.
#[test]
fn a_default_x_counts_on_no_opponent() {
    cr!("107.3a", "601.2h", "702.132a");
    interp!("default-numbers");
    assert_supported_card("Gang Up");
    let mut t = TestGame::new(2);
    // Gang Up: {X}{B} instant, assist, "Destroy target creature with power X or less."
    let mine = t.lands(P0, "Swamp", 4);
    let theirs = t.lands(P1, "Mountain", 2);
    let giant = t.battlefield(P1, "Hill Giant");
    let gu = t.hand(P0, "Gang Up");
    t.cast(P0, gu).target(Entity::Object(giant)).go();
    assert_eq!((untapped(&t, &mine), untapped(&t, &theirs)), (0, 2));
    let offered = t.asked().iter().find_map(|(_, d)| match d {
        Decision::ChooseX { max, .. } => Some(*max),
        _ => None,
    });
    assert_eq!(offered, Some(5));
    t.resolve_all();
    assert!(!t.on_battlefield(giant));
}

#[test]
fn huddle_up_with_help() {
    cr!("702.132a");
    assert_supported_card("Huddle Up");
    ruling!(
        "Huddle Up",
        "You can’t target the same player twice to have them draw two cards."
    );
    let mut t = TestGame::new(2);
    // Huddle Up: {2}{U} sorcery, assist, "Two target players each draw a card."
    let mine = t.lands(P0, "Island", 1);
    let theirs = t.lands(P1, "Forest", 2);
    let hu = t.hand(P0, "Huddle Up");
    t.answer_choose(P0, &[Entity::Player(P1)]);
    t.answer(P1, DecisionKind::Number, Answer::Number(2));
    t.cast(P0, hu)
        .targets(&[Entity::Player(P0), Entity::Player(P1)])
        .go();
    assert_eq!(untapped(&t, &mine), 0);
    assert_eq!(untapped(&t, &theirs), 0);
    let (h0, h1) = (t.hand_size(P0), t.hand_size(P1));
    t.resolve_all();
    assert_eq!(t.hand_size(P0), h0 + 1);
    assert_eq!(t.hand_size(P1), h1 + 1);
    // The same player can't be both targets: an answer naming P0 twice isn't taken.
    let mut t = TestGame::new(2);
    t.lands(P0, "Island", 3);
    let hu = t.hand(P0, "Huddle Up");
    let spell = t
        .cast(P0, hu)
        .targets(&[Entity::Player(P0), Entity::Player(P0)])
        .go();
    let chosen: Vec<Entity> = t.g.obj(spell).stack.as_deref().unwrap().chosen[0]
        .targets
        .iter()
        .flatten()
        .copied()
        .collect();
    assert_eq!(chosen.len(), 2);
    assert_ne!(chosen[0], chosen[1]);
}

/// Mana from Ancient Ziggurat ("Spend this mana only to cast a creature spell.") can't help with
/// a sorcery: what the helper may pay, and what a teammate pays by default, is what they can.
#[test]
fn the_helper_pays_only_with_mana_that_can_be_spent_on_the_spell() {
    cr!("702.132a", "106.6");
    for card in ["Ancient Ziggurat", "Play of the Game", "Charging Binox"] {
        assert_supported_card(card);
    }
    // Play of the Game: {6}{W}{W} sorcery; Charging Binox: {7}{G} creature.
    let game = |name: &str, land: &str, n: usize| {
        let mut t = TestGame::with_config(
            4,
            GameConfig {
                teams: Some(vec![0, 1, 0, 1]),
                ..Default::default()
            },
        );
        t.lands(P0, land, n);
        let ziggurats = t.lands(P2, "Ancient Ziggurat", 2);
        let islands = t.lands(P2, "Island", 4);
        let spell = t.hand(P0, name);
        let ok = t.cast(P0, spell).try_go().is_ok();
        let most = t.asked().iter().find_map(|(p, d)| match d {
            Decision::ChooseNumber { max, .. } if *p == P2 => Some(*max),
            _ => None,
        });
        (ok, untapped(&t, &ziggurats), untapped(&t, &islands), most)
    };
    assert_eq!(game("Play of the Game", "Plains", 4), (true, 2, 0, Some(4)));
    assert_eq!(game("Charging Binox", "Forest", 2), (true, 0, 0, Some(6)));
}

/// The mana the other player pays with is spent to cast the spell too, wherever it's from.
#[test]
fn a_treasure_of_the_helper_is_what_the_mana_came_from() {
    cr!("702.132a", "106.3");
    assert_supported_card("Kalain, Reclusive Painter");
    let mut t = TestGame::new(2);
    // Kalain: "Other creatures you control enter with an additional +1/+1 counter on them for
    // each mana from a Treasure spent to cast them."
    t.battlefield(P0, "Kalain, Reclusive Painter");
    t.lands(P0, "Forest", 6);
    let spec = mtg_engine::tokens::predefined("Treasure").expect("Treasure token");
    let tc = mtg_engine::replacement::TokenCreate {
        chars: mtg_engine::tokens::token_characteristics(&spec),
        card: None,
        tapped: false,
        attacking: None,
        copy_of: None,
        copy_exceptions: vec![],
    };
    t.g.create_tokens(P1, tc, 2, None);
    let binox = t.hand(P0, "Charging Binox");
    t.answer_choose(P0, &[Entity::Player(P1)]);
    t.answer(P1, DecisionKind::Number, Answer::Number(2));
    t.cast(P0, binox).go();
    t.resolve_all();
    assert_eq!(t.counters(binox, "+1/+1"), 2);
}

/// "Spend only mana produced by creatures to cast this spell" (Myr Superion's words) is about the
/// other player's mana too.
#[test]
fn what_may_be_spent_on_the_spell_binds_the_helper() {
    cr!("702.132a", "601.2h", "106.3");
    let def = crate::k702_001_010_common::custom_card(
        "Helped Myr",
        "Artifact Creature — Myr",
        "{3}",
        Some((5, 6)),
        "Assist\nSpend only mana produced by creatures to cast this spell.",
    );
    let game = |helpers: &str| {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Llanowar Elves");
        let theirs: Vec<_> = (0..2).map(|_| t.battlefield(P1, helpers)).collect();
        let myr = t.custom(P0, def.clone(), Zone::Hand(P0));
        t.answer_choose(P0, &[Entity::Player(P1)]);
        t.answer(P1, DecisionKind::Number, Answer::Number(2));
        let ok = t.cast(P0, myr).try_go().is_ok();
        (ok, untapped(&t, &theirs))
    };
    assert_eq!(game("Llanowar Elves"), (true, 0));
    assert_eq!(game("Forest"), (false, 2));
}
