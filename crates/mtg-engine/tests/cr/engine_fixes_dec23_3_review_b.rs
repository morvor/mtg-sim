//! Review of the engine fixes of Dec 23 (`engine_fixes_dec23_3.rs`), further boards: a
//! choice of one card to put onto the battlefield with other effects that stop some cards
//! from entering, and the basic lands outside a limited game after a restart and in a
//! subgame.

use crate::r601_audit_common::supported;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::game::GameConfig;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::subgame::{self, Subgame};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

fn ob(id: ObjectId) -> Entity {
    Entity::Object(id)
}

/// Lands of every color, `n` of each, for `p`.
fn mana(t: &mut TestGame, p: PlayerId, n: usize) {
    for l in ["Plains", "Island", "Swamp", "Mountain", "Forest"] {
        t.lands(p, l, n);
    }
}

/// P0 casts `name` with `method` and lets it resolve; what `p` was offered to choose from
/// meanwhile.
fn offered(t: &mut TestGame, name: &str, method: CastMethod, p: PlayerId) -> Vec<Entity> {
    supported(name);
    mana(t, P0, 3);
    let c = t.hand(P0, name);
    let from = t.asked().len();
    t.cast(P0, c).method(method).go();
    t.resolve_all();
    choices(t, p, from)
}

/// The objects `p` was offered to choose from since the `from`th question.
fn choices(t: &TestGame, p: PlayerId, from: usize) -> Vec<Entity> {
    t.asked()[from..]
        .iter()
        .filter_map(|(q, d)| match d {
            Decision::ChooseEntities { candidates, .. } if *q == p => Some(candidates.clone()),
            _ => None,
        })
        .flatten()
        .collect()
}

// --- 10. Cards that can't enter -------------------------------------------------------------------

#[test]
fn a_creature_card_that_cant_enter_from_a_graveyard_cant_be_chosen_for_exhume() {
    cr!("608.2d", "614.17d", "101.3");
    interp!("unenterable-aura-not-chosen");
    ruling!(
        "Soulless Jailer",
        "Putting a permanent card onto the battlefield from a graveyard is an impossible action"
    );
    for name in [
        "Grafdigger's Cage",
        "Weathered Runestone",
        "Soulless Jailer",
        "Kunoros, Hound of Athreos",
    ] {
        supported(name);
        let mut t = TestGame::new(2);
        t.battlefield(P1, name);
        let bears = t.graveyard(P0, "Grizzly Bears");
        t.graveyard(P0, "Hill Giant");
        assert_eq!(offered(&mut t, "Exhume", CastMethod::Normal, P0), []);
        assert_eq!(t.zone(bears), Zone::Graveyard(P0), "{name}");
        // From a hand, they can enter.
        let wurm = t.hand(P0, "Craw Wurm");
        let giant = t.hand(P0, "Hill Giant");
        t.answer_choose(P0, &[ob(wurm)]);
        let o = offered(&mut t, "Show and Tell", CastMethod::Normal, P0);
        assert!(o.contains(&ob(wurm)) && o.contains(&ob(giant)), "{name}");
        assert_eq!(t.named_on_battlefield("Craw Wurm").len(), 1);
    }
}

#[test]
fn a_creature_that_would_be_exiled_instead_can_be_chosen() {
    cr!("608.2d", "614.1a", "614.6");
    // Containment Priest: "If a nontoken creature would enter and it wasn't cast, exile it
    // instead.": a replacement effect, not an impossible option.
    supported("Containment Priest");
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Containment Priest");
    let bears = t.hand(P0, "Grizzly Bears");
    let ring = t.hand(P0, "Sol Ring");
    t.answer_choose(P0, &[ob(bears)]);
    let o = offered(&mut t, "Show and Tell", CastMethod::Normal, P0);
    assert!(o.contains(&ob(bears)) && o.contains(&ob(ring)), "{o:?}");
    assert_eq!(t.zone(bears), Zone::Exile, "{}", t.dump_log());
    assert_eq!(t.zone(ring), Zone::Hand(P0));
}

#[test]
fn one_card_from_among_others_is_one_that_can_enter() {
    cr!("608.2d", "614.17d");
    interp!("unenterable-aura-not-chosen");
    // Fetch Quest: "Mill seven cards. Then put a creature, enchantment, or land card from
    // among the milled cards onto the battlefield." With Weathered Runestone, a land card.
    let milled = ["Grizzly Bears", "Forest", "Lightning Bolt", "Hill Giant"];
    let fetch = |static_effect: &str| {
        supported(static_effect);
        let mut t = TestGame::new(2);
        t.g.player_mut(P0).library.clear();
        t.battlefield(P1, static_effect);
        let cards: Vec<ObjectId> = milled.iter().map(|c| t.library_top(P0, c)).collect();
        let o = {
            supported("Bramble Familiar // Fetch Quest");
            mana(&mut t, P0, 3);
            let c = t.hand(P0, "Bramble Familiar // Fetch Quest");
            let from = t.asked().len();
            t.cast(P0, c).method(CastMethod::Half(1)).go();
            t.resolve_all();
            choices(&t, P0, from)
        };
        let names = o.iter().filter_map(|e| e.object());
        let mut names: Vec<String> = names.map(|o| t.obj(o).chars.name.to_string()).collect();
        names.sort();
        let entered = cards.iter().filter(|c| t.on_battlefield(**c)).count();
        (names, entered, t)
    };
    // (A single option isn't asked about.)
    let (names, entered, t) = fetch("Weathered Runestone");
    assert!(names.is_empty() || names == ["Forest"], "{names:?}");
    assert_eq!(entered, 1, "{}", t.dump_log());
    assert_eq!(t.named_on_battlefield("Grizzly Bears").len(), 0);
    let (names, entered, t) = fetch("Worms of the Earth");
    assert_eq!(names, ["Grizzly Bears", "Hill Giant"]);
    assert_eq!(entered, 1, "{}", t.dump_log());
    // Elvish Rejuvenator: "You may put a land card from among them onto the battlefield
    // tapped." With Worms of the Earth there's nothing to put.
    supported("Elvish Rejuvenator");
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Worms of the Earth");
    let forest = t.library_top(P0, "Forest");
    t.answer_yes(P0, true);
    let from = t.asked().len();
    t.enter(P0, "Elvish Rejuvenator");
    t.resolve_all();
    assert_eq!(choices(&t, P0, from), []);
    assert_eq!(t.zone(forest), Zone::Library(P0));
}

#[test]
fn hypergenesis_ends_when_the_only_cards_left_cant_enter() {
    cr!("608.2c", "608.2d", "614.17d");
    interp!("unenterable-aura-not-chosen");
    supported("Hypergenesis");
    let mut t = TestGame::new(2);
    t.set_step(P1, Step::PrecombatMain);
    let worms = t.battlefield(P1, "Worms of the Earth");
    let bears = t.hand(P0, "Grizzly Bears");
    let forest = t.hand(P0, "Forest");
    let island = t.hand(P1, "Island");
    // Suspended with one time counter: cast at P0's upkeep, after no one has Worms of the
    // Earth destroyed.
    let hyper = t.exile(P0, "Hypergenesis");
    t.g.objects[hyper.0 as usize]
        .counters
        .insert("time".into(), 1);
    t.advance_to(P0, Step::Upkeep);
    t.settle();
    assert_eq!(t.stack_len(), 2);
    t.resolve();
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[ob(bears)]);
    let from = t.asked().len();
    t.resolve_all();
    assert!(t.on_battlefield(worms), "{}", t.dump_log());
    let both = [choices(&t, P0, from), choices(&t, P1, from)].concat();
    assert!(!both.contains(&ob(forest)) && !both.contains(&ob(island)));
    assert_eq!(t.named_on_battlefield("Grizzly Bears").len(), 1);
    assert_eq!(t.zone(forest), Zone::Hand(P0));
    assert_eq!(t.zone(island), Zone::Hand(P1));
}

// --- 15. Basic lands outside a limited game ---------------------------------------------------------------

fn limited_game() -> TestGame {
    TestGame::with_config(
        2,
        GameConfig {
            limited: true,
            skip_mulligans: true,
            ..Default::default()
        },
    )
}

/// How many cards of each name `p` has outside the game.
fn outside(g: &Game, p: PlayerId) -> Vec<(String, usize)> {
    let mut n = std::collections::BTreeMap::new();
    for o in &g.player(p).sideboard {
        *n.entry(g.obj(*o).chars.name.to_string()).or_insert(0) += 1;
    }
    n.into_iter().collect()
}

/// Four of each basic land, and `more`.
fn basics_and(more: &[(&str, usize)]) -> Vec<(String, usize)> {
    let basics = ["Plains", "Island", "Swamp", "Mountain", "Forest"].map(|n| (n, 4));
    let mut v: Vec<(String, usize)> = basics
        .iter()
        .chain(more)
        .map(|(n, k)| (n.to_string(), *k))
        .collect();
    v.sort();
    v
}

#[test]
fn a_restarted_limited_game_has_the_same_cards_outside() {
    cr!("728.2", "400.11a", "100.4b");
    interp!("outside-the-game-is-the-sideboard");
    let mut t = limited_game();
    t.g.add_to_sideboard(P0, vec![card::card("Hill Giant")]);
    assert_eq!(outside(&t.g, P0), basics_and(&[("Hill Giant", 1)]));
    for _ in 0..2 {
        t.set_step(P0, Step::PrecombatMain);
        let karn = t.battlefield(P0, "Karn Liberated");
        t.g.objects[karn.0 as usize]
            .counters
            .insert("loyalty".into(), 30);
        t.activate(P0, karn, 2, &[]).unwrap();
        t.g.resolve_top();
        assert_eq!(outside(&t.g, P0), basics_and(&[("Hill Giant", 1)]));
        assert_eq!(outside(&t.g, P1), basics_and(&[]));
        assert!(t.g.config.limited);
    }
}

#[test]
fn a_basic_land_brought_into_a_limited_subgame_goes_to_the_main_games_library() {
    cr!("730.4", "730.5", "400.11a");
    interp!("outside-the-game-is-the-sideboard");
    supported("North Wind Avatar");
    let mut t = limited_game();
    let library = t.library_size(P0);
    let Subgame {
        mut game,
        outside: links,
    } = subgame::begin(&mut t.g);
    game.logging = true;
    game.start();
    let mut s = TestGame {
        g: game,
        script: t.script.clone(),
    };
    assert!(s.g.config.limited);
    assert_eq!(outside(&s.g, P0), basics_and(&[]));
    // North Wind Avatar brings in a Forest; there are as many again.
    s.set_step(P0, Step::PrecombatMain);
    let forest = s.g.player(P0).sideboard.iter().copied();
    let forest = forest
        .filter(|o| s.obj(*o).chars.name == "Forest")
        .next()
        .unwrap();
    s.answer(P0, DecisionKind::YesNo, Answer::Bool(true));
    s.answer_choose(P0, &[ob(forest)]);
    mana(&mut s, P0, 3);
    let avatar = s.hand(P0, "North Wind Avatar");
    s.cast(P0, avatar).go();
    s.resolve_all();
    assert_eq!(s.zone(forest), Zone::Hand(P0), "{}", s.dump_log());
    assert_eq!(outside(&s.g, P0), basics_and(&[]));
    let cards = s.g.objects.iter().filter(|o| {
        s.g.is_live(o.id) && o.owner == P0 && !matches!(o.zone, Zone::Outside(_) | Zone::Nowhere)
    });
    let in_subgame = cards.count();
    subgame::finish(
        &mut t.g,
        Subgame {
            game: s.g.clone(),
            outside: links,
        },
    );
    // All the cards P0 owns in the subgame, the Forest among them (the lands and North Wind
    // Avatar were created in it).
    assert_eq!(t.library_size(P0), in_subgame);
    assert!(in_subgame > library);
    assert!(t
        .g
        .player(P0)
        .library
        .iter()
        .any(|o| t.obj(*o).chars.name == "Forest"));
    assert_eq!(outside(&t.g, P0), basics_and(&[]));
}
