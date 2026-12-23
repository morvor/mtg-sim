//! CR 805.4a: with shared team turns, the whole team whose turn it is is active, so "your
//! turn", "your main phase", "your untap step" and the like are those of each of its players,
//! not only of the player the engine keeps as `turn.active`. P0 and P1 against P2 and P3, in
//! P0 and P1's turn.

use crate::r506_common::go_to;

use mtg_engine::decision::{Action, Decision, SpecialAction};
use mtg_engine::events::Event;
use mtg_engine::game::GameConfig;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

const P3: PlayerId = PlayerId(3);

fn thg() -> TestGame {
    TestGame::with_config(4, GameConfig::two_headed_giant(vec![0, 0, 1, 1]))
}

/// Whether someone was asked which active player an ability refers to (CR 805.9).
fn asked_to_choose_a_player(t: &TestGame) -> bool {
    t.asked().iter().any(|(_, d)| {
        matches!(d, Decision::ChooseEntities { prompt, .. } if prompt.contains("active player"))
    })
}

/// Creatures attack as given, in P0 and P1's turn; what triggered is on the stack.
fn attack_with(t: &mut TestGame, attackers: &[(ObjectId, Entity)]) {
    t.set_step(P0, Step::BeginningOfCombat);
    t.answer(
        P0,
        DecisionKind::Attackers,
        Answer::Attackers(attackers.to_vec()),
    );
    go_to(t, Step::DeclareAttackers);
    t.settle();
}

/// Whether `p`, given priority, is offered an action `f` accepts.
fn offered(t: &mut TestGame, p: PlayerId, f: impl Fn(&Action) -> bool) -> bool {
    t.g.turn.priority = Some(p);
    t.g.recompute();
    t.g.legal_actions(p).iter().any(f)
}

/// "Any time a player has priority during their turn, that player may pay {2} and exile a
/// card with foretell from their hand face down."
#[test]
fn each_player_of_the_active_team_may_foretell() {
    cr!("702.143a", "805.4a", "805.5a");
    let can = |who: PlayerId| {
        let mut t = thg();
        t.set_step(P0, Step::PrecombatMain);
        t.lands(who, "Mountain", 3);
        let bolt = t.hand(who, "Demon Bolt");
        t.battlefield(P2, "Hill Giant");
        // They have priority: they may cast it.
        assert!(offered(
            &mut t,
            who,
            |a| matches!(a, Action::Cast { card, .. } if *card == bolt)
        ));
        offered(
            &mut t,
            who,
            |a| matches!(a, Action::Special(SpecialAction::Foretell { card }) if *card == bolt),
        )
    };
    assert_eq!((can(P0), can(P1)), (true, true));
}

/// "Any time you could cast an instant during your declare blockers step, you may cast this
/// spell by paying [cost] and returning an unblocked creature you control to its owner's
/// hand rather than paying this spell's mana cost."
#[test]
fn each_player_of_the_active_team_may_cast_for_sneak() {
    cr!("702.190a", "805.4a", "805.5a");
    let can = |who: PlayerId| {
        let mut t = thg();
        t.lands(who, "Swamp", 1);
        t.lands(who, "Mountain", 1);
        let splinter = t.hand(who, "Splinter, Hamato Yoshi");
        let shock = t.hand(who, "Shock");
        let giant = t.battlefield(who, "Hill Giant");
        attack_with(&mut t, &[(giant, Entity::Player(P2))]);
        go_to(&mut t, Step::DeclareBlockers);
        // They have priority: they may cast an instant.
        assert!(offered(
            &mut t,
            who,
            |a| matches!(a, Action::Cast { card, .. } if *card == shock)
        ));
        offered(
            &mut t,
            who,
            |a| matches!(a, Action::Cast { card, .. } if *card == splinter),
        )
    };
    assert_eq!((can(P0), can(P1)), (true, true));
}

/// "Addendum — If you cast this spell during your main phase, draw a card."
#[test]
fn addendum_works_for_each_player_of_the_active_team() {
    cr!("505.1", "805.4a");
    let drawn = |who: PlayerId| {
        let mut t = thg();
        t.set_step(P0, Step::PrecombatMain);
        t.lands(who, "Island", 3);
        let giant = t.battlefield(P2, "Hill Giant");
        let spell = t.hand(who, "Arrester's Admonition");
        let hand = t.hand_size(who);
        t.cast(who, spell).target(Entity::Object(giant)).go();
        t.resolve_all();
        t.hand_size(who) + 1 - hand
    };
    assert_eq!((drawn(P0), drawn(P1)), (1, 1));
}

/// "Whenever The Ninth Doctor becomes untapped during your untap step, you get an additional
/// upkeep step after this step."
#[test]
fn the_ninth_doctor_gives_either_player_of_the_active_team_an_upkeep() {
    cr!("502.3", "805.4a", "805.8");
    let upkeeps = |who: PlayerId| {
        let mut t = thg();
        t.set_step(P2, Step::End);
        let doctor = t.battlefield(who, "The Ninth Doctor");
        t.g.obj_mut(doctor).tapped = true;
        t.advance_to(P0, Step::Draw);
        t.g.turn.upkeeps
    };
    assert_eq!((upkeeps(P0), upkeeps(P1)), (2, 2));
}

/// "During your turn, as long as you haven't activated an exhaust ability this turn, you may
/// activate exhaust abilities as though they haven't been activated."
#[test]
fn elvish_refueler_works_for_each_player_of_the_active_team() {
    cr!("702.177b", "805.4a");
    let again = |who: PlayerId| {
        let mut t = thg();
        t.battlefield(who, "Elvish Refueler");
        let paragon = t.battlefield(who, "Pacesetter Paragon");
        t.lands(who, "Mountain", 3);
        // Its exhaust ability is activated in the other team's turn, and may be again only
        // in this team's.
        t.set_step(P2, Step::PrecombatMain);
        t.activate(who, paragon, 0, &[]).unwrap();
        t.resolve_all();
        for l in t.named_on_battlefield("Mountain") {
            t.g.obj_mut(l).tapped = false;
        }
        let paragons =
            |a: &Action| matches!(a, Action::Activate { source, .. } if *source == paragon);
        assert!(!offered(&mut t, who, paragons));
        t.advance_to(P0, Step::PrecombatMain);
        offered(&mut t, who, paragons)
    };
    assert_eq!((again(P0), again(P1)), (true, true));
}

/// "Creatures you control can boast twice during each of your turns rather than once."
#[test]
fn birgi_works_for_each_player_of_the_active_team() {
    cr!("702.142b", "805.4a");
    let boasts = |who: PlayerId| {
        let mut t = thg();
        t.battlefield(who, "Birgi, God of Storytelling // Harnfel, Horn of Bounty");
        let pup = t.battlefield(who, "Fearless Pup");
        t.lands(who, "Mountain", 9);
        attack_with(&mut t, &[(pup, Entity::Player(P2))]);
        let mut n = 0;
        while t.activate(who, pup, 0, &[]).is_ok() {
            t.resolve_all();
            n += 1;
        }
        n
    };
    assert_eq!((boasts(P0), boasts(P1)), (2, 2));
}

/// "The first spell each player casts during each of their turns may be cast without paying
/// its mana cost."
#[test]
fn weftwalking_makes_the_first_spell_of_each_player_of_the_active_team_free() {
    cr!("118.9", "805.4a");
    let mut t = thg();
    t.battlefield(P2, "Weftwalking");
    t.set_step(P0, Step::PrecombatMain);
    for who in [P0, P1] {
        let first = t.hand(who, "Craw Wurm");
        let second = t.hand(who, "Grizzly Bears");
        t.cast(who, first).method(CastMethod::Free).go();
        t.resolve_all();
        let again = t.cast(who, second).method(CastMethod::Free).try_go();
        assert!(again.is_err(), "{who:?}");
    }
    assert_eq!(t.named_on_battlefield("Craw Wurm").len(), 2);
    let bolt = t.hand(P3, "Shock");
    let theirs = t
        .cast(P3, bolt)
        .method(CastMethod::Free)
        .target(Entity::Player(P0))
        .try_go();
    assert!(theirs.is_err(), "not in P3's turn");
}

/// The player who casts the spell is the one whose turn it must be, and whose first spell,
/// even if someone else owns the card (Gonti: "You may cast that card for as long as it
/// remains exiled") or controls Weftwalking.
#[test]
fn weftwalking_looks_at_who_casts_the_spell() {
    cr!("118.9", "601.2b");
    for controller in [P0, P1] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        t.g.players[1].library.clear();
        let wurm = t.library_top(P1, "Craw Wurm");
        t.answer_choose_moved(P0, &[Entity::Object(wurm)]);
        t.enter(P0, "Gonti, Lord of Luxury");
        t.resolve_all();
        let wurm = t.g.current(wurm);
        assert_eq!(t.zone(wurm), Zone::Exile);
        t.battlefield(controller, "Weftwalking");
        t.cast(P0, wurm).method(CastMethod::Free).go();
        t.resolve_all();
        assert_eq!(t.named_on_battlefield("Craw Wurm").len(), 1);
    }
}

/// P2's `card` has exiled the named cards, each from the top of its owner's library.
fn exiled_with(t: &mut TestGame, card: &str, cards: &[(PlayerId, &str)]) -> Vec<ObjectId> {
    t.set_step(P2, Step::PrecombatMain);
    let mut out = Vec::new();
    if card == "Share the Spoils" {
        for (p, c) in cards {
            out.push(t.library_top(*p, c));
        }
        t.enter(P2, card);
        t.resolve_all();
    } else {
        t.battlefield(P2, card);
        for (p, c) in cards {
            out.push(t.library_top(*p, c));
            t.library_top(*p, "Island");
            t.library_top(*p, "Island");
            // (The second card drawn in a turn.)
            t.g.draw_cards(*p, 2);
            t.g.flush_events();
            t.resolve_all();
        }
    }
    let out: Vec<ObjectId> = out.into_iter().map(|c| t.g.current(c)).collect();
    for c in &out {
        assert_eq!(t.zone(*c), Zone::Exile, "{card}: {}", t.dump_log());
    }
    out
}

/// "During each player's turn, that player may cast a spell from among the cards they don't
/// own exiled with Ian Malcolm": each player of the active team, once.
#[test]
fn ian_malcolm_lets_each_player_of_the_active_team_cast_a_spell() {
    cr!("601.3", "805.4a");
    let mut t = thg();
    let x = exiled_with(
        &mut t,
        "Ian Malcolm, Chaotician",
        &[(P0, "Shock"), (P1, "Lightning Bolt"), (P3, "Lava Spike")],
    );
    let (shock, bolt, spike) = (x[0], x[1], x[2]);
    t.lands(P0, "Mountain", 4);
    t.lands(P1, "Mountain", 4);
    t.advance_to(P0, Step::PrecombatMain);
    let may = |t: &mut TestGame, p: PlayerId| -> Vec<bool> {
        [shock, bolt, spike]
            .iter()
            .map(|c| {
                offered(
                    t,
                    p,
                    |a| matches!(a, Action::Cast { card, .. } if card == c),
                )
            })
            .collect()
    };
    // A card a player owns isn't one they may cast; a teammate's is.
    assert_eq!(may(&mut t, P0), [false, true, true]);
    assert_eq!(may(&mut t, P1), [true, false, true]);
    assert_eq!(may(&mut t, P3), [false, false, false]);
    t.cast(P0, bolt).target(Entity::Player(P2)).go();
    t.resolve_all();
    // P0 has cast theirs; P1 hasn't.
    assert_eq!(may(&mut t, P0), [false, false, false]);
    assert_eq!(may(&mut t, P1), [true, false, true]);
    t.cast(P1, spike).target(Entity::Player(P2)).go();
    t.resolve_all();
    assert_eq!(may(&mut t, P1), [false, false, false]);
}

/// "During each player's turn, that player may play a land or cast a spell from among cards
/// exiled with this enchantment ... When they do, exile the top card of their library."
#[test]
fn share_the_spoils_lets_each_player_of_the_active_team_play_a_card() {
    cr!("601.3", "305.1", "805.4a");
    let mut t = thg();
    let x = exiled_with(
        &mut t,
        "Share the Spoils",
        &[(P0, "Forest"), (P1, "Shock"), (P2, "Swamp"), (P3, "Island")],
    );
    let (forest, shock, swamp) = (x[0], x[1], x[2]);
    t.lands(P0, "Plains", 1);
    t.advance_to(P0, Step::PrecombatMain);
    let tops = [
        t.library_top(P0, "Hill Giant"),
        t.library_top(P1, "Hill Giant"),
    ];
    t.cast(P0, shock).target(Entity::Player(P2)).go();
    t.resolve_all();
    assert_eq!(t.zone(t.g.current(tops[0])), Zone::Exile);
    assert_eq!(t.zone(t.g.current(tops[1])), Zone::Library(P1));
    assert!(t.play_land(P0, forest).is_err(), "one card each turn");
    t.play_land(P1, forest).unwrap();
    t.g.flush_events();
    t.resolve_all();
    assert_eq!(t.zone(t.g.current(tops[1])), Zone::Exile);
    assert!(t.play_land(P1, swamp).is_err(), "one card each turn");
}

/// "Reveal the first card you draw on each of your turns. Whenever you reveal a land card this
/// way, draw a card."
#[test]
fn keranos_reveals_the_first_draw_of_either_player_of_the_active_team() {
    cr!("121.1", "805.4a", "805.4b");
    let drawn = |who: PlayerId| {
        let mut t = thg();
        t.battlefield(who, "Keranos, God of Storms");
        t.library_top(who, "Island");
        t.library_top(who, "Island");
        t.set_step(P2, Step::End);
        let hand = t.hand_size(who);
        t.advance_to(P0, Step::Draw);
        t.resolve_all();
        t.hand_size(who) - hand
    };
    assert_eq!((drawn(P0), drawn(P1)), (2, 2));
}

/// "As a player's precombat main phase begins, that player puts a lore counter on each Saga
/// they control".
#[test]
fn sagas_of_each_player_of_the_active_team_get_a_lore_counter() {
    cr!("505.4", "715.3c", "805.4a");
    let lore = |who: PlayerId| {
        let mut t = thg();
        let saga = t.battlefield(who, "History of Benalia");
        t.set_step(P0, Step::Draw);
        t.advance_to(P0, Step::PrecombatMain);
        t.counters(saga, "lore")
    };
    assert_eq!((lore(P0), lore(P1), lore(P2)), (1, 1, 0));
}

/// "If the active player controls one or more Attractions", they roll to visit them.
#[test]
fn each_player_of_the_active_team_rolls_to_visit_their_attractions() {
    cr!("505.5", "805.4a");
    // Information Booth: "Visit — Draw a card.", with 2 and 6 lit up.
    let mut t = thg();
    for who in [P0, P1, P2] {
        t.battlefield(who, "Information Booth");
    }
    t.set_step(P0, Step::Draw);
    let hands = |t: &TestGame| [P0, P1, P2].map(|p| t.hand_size(p));
    let before = hands(&t);
    t.g.dice.loaded.push_back(2);
    t.g.dice.loaded.push_back(2);
    t.advance_to(P0, Step::PrecombatMain);
    t.resolve_all();
    let after = hands(&t);
    let drew: Vec<usize> = (0..3).map(|i| after[i] - before[i]).collect();
    assert_eq!(drew, [1, 1, 0]);
}

/// "At the beginning of enchanted player's upkeep, that player mills two cards.": the ability
/// triggers once, and "that player" is the enchanted one, not an active player its controller
/// chooses (CR 805.9 is about abilities that say "the active player").
#[test]
fn that_player_of_enchanted_players_upkeep_is_the_enchanted_player() {
    cr!("503.1a", "805.4a", "805.4d");
    for enchanted in [P0, P1] {
        let mut t = thg();
        let curse = t.battlefield(P2, "Curse of the Bloody Tome");
        t.g.obj_mut(curse).attached_to = Some(Entity::Player(enchanted));
        t.g.recompute();
        t.set_step(P2, Step::End);
        t.advance_to(P0, Step::Upkeep);
        t.resolve_all();
        let milled = [P0, P1].map(|p| t.graveyard_size(p));
        let want = [P0, P1].map(|p| if p == enchanted { 2 } else { 0 });
        assert_eq!(milled, want, "{enchanted:?}: {}", t.dump_log());
        assert!(!asked_to_choose_a_player(&t), "no active player to choose");
    }
}

/// "At the beginning of the upkeep of enchanted creature's controller, that player draws
/// a card.", whichever player of the active team they are.
#[test]
fn that_player_of_the_upkeep_of_enchanted_creatures_controller_is_that_controller() {
    cr!("503.1a", "805.4a");
    let mut t = thg();
    let giant = t.battlefield(P1, "Hill Giant");
    let aura = t.battlefield(P2, "Super Intelligence");
    t.g.obj_mut(aura).attached_to = Some(Entity::Object(giant));
    t.g.recompute();
    t.set_step(P2, Step::End);
    let hands = [P0, P1].map(|p| t.hand_size(p));
    t.advance_to(P0, Step::Upkeep);
    t.resolve_all();
    let drew = [t.hand_size(P0) - hands[0], t.hand_size(P1) - hands[1]];
    assert_eq!(drew, [0, 1], "P1 draws");
    assert!(!asked_to_choose_a_player(&t), "no active player to choose");
}

/// "At the beginning of enchanted player's first upkeep each turn, that player gets an
/// additional upkeep step after this step.": the team takes it.
#[test]
fn paradox_haze_gives_the_team_of_the_enchanted_player_an_upkeep() {
    cr!("500.9", "805.4a", "805.8");
    for enchanted in [P0, P1] {
        let mut t = thg();
        let haze = t.battlefield(P2, "Paradox Haze");
        t.g.obj_mut(haze).attached_to = Some(Entity::Player(enchanted));
        t.g.recompute();
        t.set_step(P2, Step::End);
        t.advance_to(P0, Step::Draw);
        assert_eq!(t.g.turn.upkeeps, 2, "{enchanted:?}");
        assert!(!asked_to_choose_a_player(&t), "no active player to choose");
    }
}

/// "Cast this spell only during an opponent's turn. Tap target creature that player controls.
/// That creature deals damage equal to its power to the player.": the active player is the one
/// who controls the target.
#[test]
fn delirium_can_target_a_creature_of_each_player_of_the_active_team() {
    cr!("115.1", "805.4a", "805.9");
    interp!("active-player-who-controls-the-target");
    for who in [P0, P1] {
        let mut t = thg();
        let giant = t.battlefield(who, "Hill Giant");
        t.set_step(P0, Step::PrecombatMain);
        t.lands(P2, "Swamp", 1);
        t.lands(P2, "Mountain", 3);
        let spell = t.hand(P2, "Delirium");
        let life = t.life(who);
        t.cast(P2, spell).target(Entity::Object(giant)).go();
        t.resolve_all();
        assert!(t.g.obj(giant).tapped);
        assert_eq!(t.life(who), life - 3);
        // Teammates share their life total (CR 810.4): it's that player who was dealt it.
        let dealt: Vec<Entity> =
            t.g.turn_events
                .iter()
                .filter_map(|e| match e {
                    Event::Damage { target, .. } => Some(*target),
                    _ => None,
                })
                .collect();
        assert_eq!(dealt, [Entity::Player(who)]);
        assert!(!asked_to_choose_a_player(&t));
    }
}

/// "At the beginning of that combat, untap all creatures you control": an effect that waits
/// for the added combat phase waits for it once, and there's no active player to choose.
#[test]
fn an_added_combat_phase_is_the_teams() {
    cr!("500.8", "805.8");
    interp!("questions-only-for-a-choice");
    let mut t = thg();
    t.battlefield(P1, "Moraug, Fury of Akoum");
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.set_step(P0, Step::PrecombatMain);
    let forest = t.hand(P1, "Forest");
    t.play_land(P1, forest).unwrap();
    t.g.flush_events();
    t.resolve_all();
    t.g.obj_mut(bears).tapped = true;
    go_to(&mut t, Step::BeginningOfCombat);
    t.settle();
    assert_eq!(t.stack_len(), 1, "it untaps them once");
    t.resolve_all();
    assert!(!t.g.obj(bears).tapped);
    assert!(!asked_to_choose_a_player(&t));
}

/// "Skip your draw step.": the team of the player skips it, whichever of its players that is.
#[test]
fn a_team_skips_the_step_an_effect_makes_either_player_skip() {
    cr!("614.10", "805.8");
    for (who, skipped) in [(P0, true), (P1, true), (P2, false)] {
        let mut t = thg();
        t.battlefield(who, "Necropotence");
        t.set_step(P2, Step::End);
        let hands = [P0, P1].map(|p| t.hand_size(p));
        t.advance_to(P0, Step::PrecombatMain);
        let drew = [t.hand_size(P0) - hands[0], t.hand_size(P1) - hands[1]];
        let each = usize::from(!skipped);
        assert_eq!(drew, [each, each], "{who:?}");
    }
}

/// A player who has left the game has no step to skip, so the rest of the team doesn't.
#[test]
fn a_skip_of_a_player_who_left_doesnt_skip_the_teams_step() {
    cr!("614.10", "805.8");
    for leaves in [true, false] {
        // P0 is the archenemy; the heroes P1 and P2 take their turns together.
        let mut t = TestGame::with_config(3, GameConfig::archenemy_game(vec![0, 1, 1]));
        // "At the beginning of your upkeep, you may search your library for a basic land card
        // ... If you do, you skip your draw step this turn."
        t.battlefield(P2, "Elfhame Sanctuary");
        t.library_top(P2, "Forest");
        t.set_step(P0, Step::End);
        t.answer(P2, DecisionKind::YesNo, Answer::Bool(true));
        t.advance_to(P1, Step::Upkeep);
        t.resolve_all();
        if leaves {
            t.g.player_loses(P2);
            t.settle();
        }
        let hand = t.hand_size(P1);
        t.advance_to(P1, Step::PrecombatMain);
        assert_eq!(t.hand_size(P1) - hand, usize::from(leaves));
    }
}

/// "If you would begin your draw step, you may skip that step instead. If you do, you gain 2
/// life.": the player whose draw step it is about decides, for the team.
#[test]
fn the_player_who_may_skip_a_step_decides_for_the_team() {
    cr!("614.10", "805.8");
    for who in [P0, P1] {
        for skip in [true, false] {
            let mut t = thg();
            t.battlefield(who, "Fasting");
            t.set_step(P2, Step::End);
            t.answer(who, DecisionKind::YesNo, Answer::Bool(skip));
            let (hand, life) = (t.hand_size(P0), t.life(P0));
            t.advance_to(P0, Step::PrecombatMain);
            let asked: Vec<PlayerId> = t
                .asked()
                .iter()
                .filter(
                    |(_, d)| matches!(d, Decision::YesNo { prompt, .. } if prompt.contains("Skip")),
                )
                .map(|(p, _)| *p)
                .collect();
            assert_eq!(asked, [who]);
            assert_eq!(t.hand_size(P0) - hand, usize::from(!skip), "{who:?}");
            assert_eq!(t.life(P0) - life, if skip { 2 } else { 0 });
        }
    }
}

/// "{3}, {T}: Choose target non-Wall creature the active player has controlled continuously
/// since the beginning of the turn. That player may pay {X} ...": the creature's controller
/// is asked.
#[test]
fn arcums_whistle_asks_the_active_player_who_controls_the_target() {
    cr!("805.4a", "805.9");
    interp!("active-player-who-controls-the-target");
    for who in [P0, P1] {
        let mut t = thg();
        let giant = t.battlefield(who, "Hill Giant");
        let whistle = t.battlefield(P2, "Arcum's Whistle");
        t.lands(P2, "Wastes", 3);
        for p in [P0, P1] {
            t.lands(p, "Wastes", 4);
        }
        t.set_step(P0, Step::PrecombatMain);
        t.g.turn.priority = Some(P2);
        let before = t.asked().len();
        t.activate(P2, whistle, 0, &[Entity::Object(giant)])
            .unwrap();
        t.resolve_all();
        let asked: Vec<PlayerId> = t.asked()[before..]
            .iter()
            .filter(|(p, d)| !matches!(d, Decision::Priority { .. }) && [P0, P1].contains(p))
            .map(|(p, _)| *p)
            .collect();
        assert!(asked.contains(&who), "{who:?}: {asked:?}");
        assert!(asked.iter().all(|p| *p == who), "{asked:?}");
        assert!(!asked_to_choose_a_player(&t));
    }
}
