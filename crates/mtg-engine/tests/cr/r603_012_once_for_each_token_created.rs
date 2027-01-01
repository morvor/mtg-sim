//! CR 603.12a: "Create a ... token. When you do, ..." with an effect that creates twice as many:
//! the reflexive ability triggers once for each token, and "that token" of each of the abilities
//! is the one created that time.

use mtg_engine::testing::*;
use mtg_engine::turn::Step;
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
