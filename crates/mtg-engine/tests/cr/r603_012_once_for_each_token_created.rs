//! CR 603.12a: "Create a ... token. When you do, ..." with an effect that creates twice as many:
//! the reflexive ability triggers once for each token, and "that token" of each of the abilities
//! is the one created that time.

use mtg_engine::ability::{Body, Effect, PlayerRef, TokenSpec, Value};
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::{CardType, Color, ColorSet};
use mtg_engine::*;

fn attached_to(t: &TestGame, id: ObjectId) -> Option<Entity> {
    t.obj_now(id).attached_to
}

/// The two tokens with this name.
fn two(t: &TestGame, name: &str) -> [ObjectId; 2] {
    let found = t.named_on_battlefield(name);
    assert_eq!(found.len(), 2, "{name}: {}", t.dump_log());
    [found[0], found[1]]
}

/// "When Dáin enters, create a colorless Equipment artifact token named Axe .... When you do,
/// attach it to target creature you control."
#[test]
fn each_axe_is_attached_to_the_target_of_its_own_ability() {
    cr!("603.12a", "603.12", "301.5b");
    interp!("reflexive-trigger-per-specified-token");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Doubling Season");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let giant = t.battlefield(P0, "Hill Giant");
    t.enter(P0, "Dáin Ironfoot");
    t.settle();
    t.answer_targets(P0, &[bears.into()]);
    t.answer_targets(P0, &[giant.into()]);
    t.resolve();
    t.settle();
    assert_eq!(t.stack_len(), 2);
    t.resolve_all();
    let hosts = two(&t, "Axe").map(|a| attached_to(&t, a));
    assert!(hosts.contains(&Some(bears.into())), "{hosts:?}");
    assert!(hosts.contains(&Some(giant.into())), "{hosts:?}");
    assert_eq!((t.pt(bears), t.pt(giant)), ((3, 2), (4, 3)));
}

/// "... create a 2/1 white and black Inkling creature token with flying. When you do, return up
/// to one target Aura or Equipment card from your graveyard to the battlefield attached to that
/// token." and "... create a 1/1 black Assassin creature token with menace. When you do, return
/// target Equipment card from your graveyard to the battlefield, then attach it to that token."
#[test]
fn each_card_returned_is_attached_to_the_token_created_that_time() {
    cr!("603.12a", "603.12");
    interp!("reflexive-trigger-per-specified-token");
    for (source, cards, token) in [
        (
            "Forum Filibuster",
            ["Holy Strength", "Bonesplitter"],
            "Inkling Token",
        ),
        (
            "Ratonhnhaké꞉ton",
            ["Shuko", "Bonesplitter"],
            "Assassin Token",
        ),
    ] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Doubling Season");
        let source = t.battlefield(P0, source);
        let cards = cards.map(|c| t.graveyard(P0, c));
        for c in cards {
            t.answer_targets(P0, &[c.into()]);
        }
        if token == "Inkling Token" {
            t.advance_to(P0, Step::Upkeep);
        } else {
            t.attack(&[(source, P1.into())], &[]);
        }
        t.settle();
        t.resolve_all();
        let tokens = two(&t, token);
        let asked = t.asked();
        let to_attach = |d: &mtg_engine::decision::Decision| format!("{d:?}").contains("attach");
        assert!(!asked.iter().any(|(_, d)| to_attach(d)), "{token}");
        let hosts = cards.map(|c| attached_to(&t, c));
        for token in tokens {
            assert!(hosts.contains(&Some(token.into())), "{hosts:?}");
        }
    }
}

/// Peregrin Took's Food comes once for both Inklings, if Doubling Season applies first ("those
/// tokens plus an additional Food token"). What the effect says of the token applies to it too
/// (Peregrin Took's ruling), so each ability can attach its card to it.
#[test]
fn a_token_added_once_for_both_is_one_each_ability_is_about() {
    cr!("603.12a", "616.1", "303.4d");
    interp!("reflexive-trigger-per-specified-token");
    ruling!(
        "Peregrin Took",
        "Anything else specified in the effect creating the token (such as tapped or \"Exile that token at end of combat\") applies to both the original tokens and the Food."
    );
    let mut t = TestGame::new(2);
    for name in ["Doubling Season", "Peregrin Took", "Forum Filibuster"] {
        t.battlefield(P0, name);
    }
    // "Enchant permanent": the Inkling or the Food.
    for _ in 0..2 {
        let aura = t.graveyard(P0, "Confiscate");
        t.answer_targets(P0, &[aura.into()]);
    }
    t.answer(P0, DecisionKind::Option, Answer::Index(0));
    let from = t.asked().len();
    t.advance_to(P0, Step::Upkeep);
    t.settle();
    t.resolve_all();
    let inklings = two(&t, "Inkling Token");
    let food = t.named_on_battlefield("Food Token");
    assert_eq!(food.len(), 1, "{}", t.dump_log());
    let asked = t.asked()[from..].to_vec();
    let hosts: Vec<Vec<Entity>> = (asked.iter())
        .filter_map(|(_, d)| match d {
            Decision::ChooseEntities {
                prompt, candidates, ..
            } if prompt.contains("attach") => Some(candidates.clone()),
            _ => None,
        })
        .collect();
    let of = |inkling: ObjectId| vec![Entity::from(inkling), food[0].into()];
    assert_eq!(hosts.len(), 2);
    assert!(hosts.contains(&of(inklings[0])) && hosts.contains(&of(inklings[1])));
}

/// "Each player creates a 1/1 white Soldier creature token. When they do, they gain 1 life." (no
/// card says this): the one whose tokens are doubled gains it twice. "Each player creates ..., then
/// gains 1 life. When they do, ..." is about the life, which each gains once.
#[test]
fn each_players_ability_triggers_once_for_each_token_that_player_created() {
    cr!("603.12a", "608.2e");
    interp!("reflexive-trigger-per-specified-token");
    let soldier = TokenSpec {
        name: "Soldier".into(),
        colors: ColorSet::single(Color::White),
        supertypes: vec![],
        card_types: vec![CardType::Creature],
        subtypes: vec!["Soldier".into()],
        power: Some(1),
        toughness: Some(1),
        abilities: vec![],
        scryfall_name: None,
        pt_values: None,
    };
    let they = PlayerRef::Iterated;
    let create = Effect::CreateToken {
        spec: soldier,
        count: Value::c(1),
        controller: they.clone(),
        tapped: false,
        attacking: false,
    };
    let gain = Effect::GainLife {
        who: they,
        n: Value::c(1),
    };
    let when_they_do = Effect::Reflexive {
        body: Box::new(Body::effect(gain.clone())),
    };
    for (instructions, life) in [
        (vec![create.clone(), when_they_do.clone()], [21, 22]),
        (vec![create, gain, when_they_do], [22, 22]),
    ] {
        let mut t = TestGame::new(2);
        t.battlefield(P1, "Doubling Season");
        let effect = Effect::ForEachPlayer {
            who: PlayerRef::EachPlayer,
            effect: Box::new(Effect::Seq(instructions)),
        };
        let mut ctx = mtg_engine::eval::Ctx::new(None, P0);
        t.g.exec(&effect, &mut ctx);
        t.settle();
        t.resolve_all();
        assert_eq!(t.named_on_battlefield("Soldier").len(), 3);
        assert_eq!([P0, P1].map(|p| t.life(p)), life);
    }
}

/// "Create a Monster Role token attached to target creature you control. When you do, that
/// creature fights up to one target creature you don't control."
#[test]
fn curse_of_the_werefox_fights_once_for_each_role_created() {
    cr!("603.12a", "603.12", "303.7a", "704.5z");
    interp!("reflexive-trigger-per-specified-token");
    for doubled in [false, true] {
        let mut t = TestGame::new(2);
        if doubled {
            t.battlefield(P0, "Doubling Season");
        }
        let wurm = t.battlefield(P0, "Craw Wurm");
        let bears = t.battlefield(P1, "Grizzly Bears");
        let lions = t.battlefield(P1, "Savannah Lions");
        let card = t.hand(P0, "Curse of the Werefox");
        t.g.players[0]
            .mana_pool
            .add_type(mtg_engine::mana::ManaType::G, 3);
        t.g.turn.priority = Some(P0);
        t.cast(P0, card).target(wurm).go();
        t.answer_targets(P0, &[bears.into()]);
        t.answer_targets(P0, &[lions.into()]);
        t.resolve_all();
        assert!(t.in_graveyard(P1, "Grizzly Bears"));
        assert_eq!(t.in_graveyard(P1, "Savannah Lions"), doubled);
        assert_eq!(t.named_on_battlefield("Monster").len(), 1);
        assert_eq!(t.pt(wurm), (7, 5));
    }
}
