//! What the review of rulings-oct26-1 added to its tests: Proft cast by every route to the
//! stack, Draconic Visitor with effects that change, grant to or copy the tokens, Darksteel
//! Angel's controls, the halves of a few rulings the first tests left out, and the engine bugs
//! it found.

use crate::r_oct26_1_common::*;
use crate::r_p108_common::two_headed_giant;
use crate::r_s01_common::{custom_card, supported, tokens};
use crate::r_s02_common::{can_cast, destroy};
use crate::r_s04_common::add_mana;
use crate::r_s05_common::{enter, move_to};
use crate::r_s06_common::activate_containing;
use crate::r_s07_common::has_kw;
use crate::r_s08_common::legal_cast_methods;
use crate::r_s25_common::{abilities_from, cast_new};
use mtg_engine::decision::Answer;
use mtg_engine::game::GameResult;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::{CastMethod, GameObject, ObjKind, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

/// Casts Uldaros Theorix ("When Uldaros Theorix enters, if you cast him, exile up to one
/// target nonland card of each card type from your graveyard. Copy those cards. You may cast
/// any number of spells with total mana value 6 or less from among the copies without paying
/// their mana costs.") in the game `new` makes, with `name` in P0's graveyard, and tries to
/// cast the copy of that card. The game after his ability has resolved, a copy that could be
/// cast on the stack.
fn uldaros_casts_a_copy_of(name: &str, new: impl Fn() -> TestGame) -> TestGame {
    supported("Uldaros Theorix");
    let run = |pick: Option<Entity>| {
        let mut t = new();
        add_mana(&mut t, P0, ManaType::U, 1);
        add_mana(&mut t, P0, ManaType::B, 2);
        add_mana(&mut t, P0, ManaType::C, 3);
        let original = t.graveyard(P0, name);
        let uldaros = t.hand(P0, "Uldaros Theorix");
        t.answer_targets(P0, &[e(original)]);
        t.cast(P0, uldaros).go();
        t.resolve();
        t.settle();
        if let Some(copy) = pick {
            t.answer_choose(P0, &[copy]);
        }
        t.resolve();
        assert_eq!(t.zone(original), Zone::Exile);
        let is_copy = |o: &&GameObject| o.kind == ObjKind::CardCopy && o.chars.name == name;
        let copy = t.g.objects.iter().find(is_copy).map(|o| e(o.id));
        (t, copy)
    };
    // The copy's id is the same in each game.
    let (_, copy) = run(None);
    assert!(copy.is_some(), "a copy of the card");
    run(copy).0
}

// --- Proft --------------------------------------------------------------------------------------

const PROFT: &str = "Proft, Sinister Mastermind";

/// A game with three Swamps on P0's side and `n` cards in P0's graveyard.
fn with_graveyard(n: usize) -> TestGame {
    let mut t = TestGame::new(2);
    t.lands(P0, "Swamp", 3);
    for _ in 0..n {
        t.graveyard(P0, "Forest");
    }
    t
}

fn profts(t: &TestGame) -> usize {
    t.named_on_battlefield(PROFT).len()
}

/// "You can't cast this spell unless there are seven or more cards in your graveyard." Cast
/// from elsewhere, he takes nothing off that count.
#[test]
fn proft_from_a_library_or_exile_needs_seven_cards_in_the_graveyard() {
    cr!("601.3", "601.2e");
    supported(PROFT);
    supported("Vizier of the Menagerie");
    supported("Act on Impulse");
    for n in [6, 7] {
        // "You may cast creature spells from the top of your library."
        let mut t = with_graveyard(n);
        t.battlefield(P0, "Vizier of the Menagerie");
        let proft = t.library_top(P0, PROFT);
        assert_eq!(can_cast(&mut t, P0, proft, CastMethod::Normal), n == 7);
        assert_eq!(t.cast(P0, proft).try_go().is_ok(), n == 7, "{n}");
        t.resolve_all();
        assert_eq!(profts(&t), usize::from(n == 7), "{n}");
        // "Exile the top three cards of your library. Until end of turn, you may play those
        // cards." (Act on Impulse is the last of the cards in the graveyard.)
        let mut t = with_graveyard(n - 1);
        let proft = t.library_top(P0, PROFT);
        cast_resolve(&mut t, P0, "Act on Impulse", &[]);
        let proft = t.g.current(proft);
        assert_eq!((t.zone(proft), t.graveyard_size(P0)), (Zone::Exile, n));
        add_mana(&mut t, P0, ManaType::B, 3);
        assert_eq!(can_cast(&mut t, P0, proft, CastMethod::Normal), n == 7);
        assert_eq!(t.cast(P0, proft).try_go().is_ok(), n == 7, "{n}");
        t.resolve_all();
        assert_eq!(profts(&t), usize::from(n == 7), "{n}");
    }
}

/// As a spell or ability resolves, and as a copy of the card: he isn't among the cards of the
/// graveyard he leaves, and the graveyard that counts is his caster's.
#[test]
fn proft_cast_during_a_resolution_doesnt_count_himself() {
    cr!("601.2a", "601.2e", "608.2g", "707.12");
    ruling!(
        "Proft, Sinister Mastermind",
        "If an effect allows you to cast this card from your graveyard, there need to be seven other cards in your graveyard to cast it."
    );
    supported("Conduit of Worlds");
    supported("Tinybones, the Pickpocket");
    for n in [6, 7] {
        let cast = usize::from(n == 7);
        // Conduit of Worlds: "Choose target nonland permanent card in your graveyard. If you
        // haven't cast a spell this turn, you may cast that card."
        let mut t = with_graveyard(n);
        let conduit = t.battlefield(P0, "Conduit of Worlds");
        let proft = t.graveyard(P0, PROFT);
        t.answer_targets(P0, &[e(proft)]);
        t.answer_yes(P0, true);
        t.activate(P0, conduit, 0, &[]).unwrap();
        t.resolve_all();
        assert_eq!(profts(&t), cast, "{n}");
        assert_eq!(t.graveyard_size(P0), n + 1 - cast);
        // Tinybones: "you may cast target nonland permanent card from that player's
        // graveyard". The cards of P1's graveyard don't count, nor does he.
        for theirs in [0, 9] {
            let mut t = with_graveyard(n);
            let tinybones = t.battlefield(P0, "Tinybones, the Pickpocket");
            let proft = t.graveyard(P1, PROFT);
            for _ in 0..theirs {
                t.graveyard(P1, "Forest");
            }
            t.answer_targets(P0, &[e(proft)]);
            t.answer_yes(P0, true);
            t.attack(&[(tinybones, P1.into())], &[]);
            t.resolve_all();
            assert_eq!(profts(&t), cast, "{n}, {theirs} of P1's");
            assert_eq!(t.graveyard_size(P1), theirs + 1 - cast);
        }
        // Uldaros Theorix exiles the card: the copy isn't cast from the graveyard at all.
        let mut t = uldaros_casts_a_copy_of(PROFT, || with_graveyard(n));
        assert_eq!(t.graveyard_size(P0), n);
        t.resolve_all();
        assert_eq!(profts(&t), cast, "{n}");
        assert_eq!(tokens(&t, P0).len(), cast, "{n}");
    }
}

/// "It doesn't matter if a rule or effect would make the casting of the spell illegal while
/// determining and paying that spell's costs" (CR 601.6): Proft escapes with seven other cards
/// in the graveyard, though exiling three of them leaves four.
#[test]
fn proft_escapes_though_the_cost_leaves_too_few_cards() {
    cr!("601.6", "601.2e", "702.138a");
    supported("Underworld Breach");
    let escape = CastMethod::Keyword(KeywordKind::Escape);
    for n in [6, 7] {
        let mut t = with_graveyard(n);
        t.battlefield(P0, "Underworld Breach");
        let proft = t.graveyard(P0, PROFT);
        let listed = legal_cast_methods(&mut t, P0, proft);
        assert_eq!(listed.contains(&escape), n == 7, "{listed:?}");
        let r = t.cast(P0, proft).method(escape.clone()).try_go();
        assert_eq!(r.is_ok(), n == 7, "{n}");
        assert_eq!(t.graveyard_size(P0), if n == 7 { 4 } else { 7 });
        t.resolve_all();
        assert_eq!(profts(&t), usize::from(n == 7));
    }
}

// --- Draconic Visitor ---------------------------------------------------------------------------

const VISITOR: &str = "Draconic Visitor";

fn dragons(t: &TestGame, p: PlayerId) -> Vec<ObjectId> {
    tokens(t, p)
        .into_iter()
        .filter(|id| t.obj(*id).chars.has_subtype("Dragon"))
        .collect()
}

/// The ruling's own example, "That token gains haste": it isn't one of the token's
/// characteristics, so the Dragon gains it.
#[test]
fn draconic_visitors_dragons_gain_haste_and_leave_at_the_end_step() {
    cr!("614.1a", "614.6");
    ruling!(
        "Draconic Visitor",
        "Anything else specified in the effect creating the tokens (such as tapped, attacking, \"That token gains haste,\" or \"Exile that token at end of combat\") still applies."
    );
    supported("Saheeli Rai");
    supported("Venser, Fervent Forger");
    // Saheeli Rai: "Create a token that's a copy of target artifact or creature you control,
    // except it's an artifact in addition to its other types. That token gains haste. Exile
    // it at the beginning of the next end step."
    let mut t = TestGame::new(2);
    t.battlefield(P0, VISITOR);
    let ornithopter = t.battlefield(P0, "Ornithopter");
    let saheeli = t.battlefield(P0, "Saheeli Rai");
    set_loyalty(&mut t, saheeli, 3);
    use_loyalty(&mut t, P0, saheeli, -2, &[e(ornithopter)]);
    t.resolve_all();
    // Venser: "Create two tokens that are copies of target permanent an opponent controls.
    // They gain haste. At the beginning of the next end step, sacrifice them."
    let mut u = TestGame::new(2);
    u.battlefield(P0, VISITOR);
    let ornithopter = u.battlefield(P1, "Ornithopter");
    u.answer(P0, DecisionKind::Modes, Answer::Indices(vec![1]));
    u.answer_targets(P0, &[e(ornithopter)]);
    enter(&mut u, P0, "Venser, Fervent Forger");
    u.resolve_all();
    for (mut t, n) in [(t, 1), (u, 2)] {
        let ds = dragons(&t, P0);
        assert_eq!((ds.len(), tokens(&t, P0).len()), (n, n));
        for d in &ds {
            assert_eq!(t.pt(*d), (5, 5));
            assert!(!t.obj(*d).is(CardType::Artifact));
            assert!(has_kw(&t, *d, KeywordKind::Haste) && has_kw(&t, *d, KeywordKind::Flying));
        }
        t.advance_to(P0, Step::End);
        t.resolve_all();
        assert!(tokens(&t, P0).is_empty());
    }
}

/// Gather Specimens ("If a creature would enter the battlefield under an opponent's control
/// this turn, it enters under your control instead.") changes under whose control the tokens
/// enter, not under whose control they're created: only the Visitor of the player who creates
/// them applies.
#[test]
fn draconic_visitor_of_the_player_taking_the_tokens_doesnt_apply() {
    cr!("614.1a", "616.1", "616.1b");
    ruling!(
        "Draconic Visitor",
        "If an effect changes under whose control a token would enter the battlefield, that effect applies after Draconic Visitor's effect is able to be applied."
    );
    supported("Gather Specimens");
    supported("Sram's Expertise");
    for (mine, theirs) in [(false, true), (true, false), (true, true)] {
        let mut t = TestGame::new(2);
        if mine {
            t.battlefield(P0, VISITOR);
        }
        if theirs {
            t.battlefield(P1, VISITOR);
        }
        cast_resolve(&mut t, P1, "Gather Specimens", &[]);
        // "Create three 1/1 colorless Servo artifact creature tokens."
        cast_resolve(&mut t, P0, "Sram's Expertise", &[]);
        assert!(tokens(&t, P0).is_empty());
        assert_eq!(tokens(&t, P1).len(), 3);
        assert_eq!(dragons(&t, P1).len(), if mine { 3 } else { 0 });
    }
}

/// The token a copy of an artifact spell becomes isn't created (CR 111.13); and of the tokens
/// one instruction creates, only the artifacts become Dragons.
#[test]
fn draconic_visitor_replaces_only_artifact_tokens_that_are_created() {
    cr!("111.13", "614.1a");
    let mut t = uldaros_casts_a_copy_of("Mind Stone", || {
        let mut t = TestGame::new(2);
        t.battlefield(P0, VISITOR);
        t
    });
    t.resolve_all();
    let stones = named(&t, P0, "Mind Stone");
    assert_eq!(stones.len(), 1);
    assert_eq!(tokens(&t, P0), stones);
    // Farmer Cotton: "create X 1/1 white Halfling creature tokens and X Food tokens."
    supported("Farmer Cotton");
    let mut t = TestGame::new(2);
    t.battlefield(P0, VISITOR);
    t.lands(P0, "Forest", 3);
    t.lands(P0, "Plains", 1);
    let cotton = t.hand(P0, "Farmer Cotton");
    t.cast(P0, cotton).x(2).go();
    t.resolve_all();
    assert_eq!(tokens(&t, P0).len(), 4);
    assert_eq!(dragons(&t, P0).len(), 2);
    assert_eq!(named(&t, P0, "Halfling Token").len(), 2);
}

// --- Darksteel Angel ----------------------------------------------------------------------------

const ANGEL: &str = "Darksteel Angel";

/// The controls for `darksteel_angel_stops_every_way_of_losing_and_of_an_opponent_winning`:
/// each cause alone ends the game without her. Once she's gone, 0 life and poison still do;
/// an earlier draw from an empty library (CR 704.5b: "since the last time state-based actions
/// were checked") and an effect that has resolved don't.
#[test]
fn what_darksteel_angel_stops_ends_the_game_without_her() {
    cr!("704.5a", "704.5b", "704.5c", "104.3e");
    let causes: [(&str, bool, fn(&mut TestGame)); 4] = [
        ("0 or less life", true, |t| {
            t.g.lose_life(P0, 25);
        }),
        ("ten poison counters", true, |t| {
            t.g.add_counters(Entity::Player(P0), counters::POISON, 10, None);
        }),
        ("a draw from an empty library", false, |t| {
            t.g.players[0].library.clear();
            t.g.draw_cards(P0, 1);
        }),
        ("Door to Nothingness", false, |t| {
            let door = t.battlefield(P1, "Door to Nothingness");
            for ty in [
                ManaType::W,
                ManaType::U,
                ManaType::B,
                ManaType::R,
                ManaType::G,
            ] {
                add_mana(t, P1, ty, 2);
            }
            t.activate(P1, door, 0, &[P0.into()]).unwrap();
            t.resolve_all();
        }),
    ];
    for (why, lasts, cause) in causes {
        let mut t = TestGame::new(2);
        cause(&mut t);
        t.settle();
        assert!(t.has_lost(P0), "{why}");
        assert_eq!(t.g.result, Some(GameResult::Win(vec![P1])), "{why}");
        let mut t = TestGame::new(2);
        let angel = t.battlefield(P0, ANGEL);
        cause(&mut t);
        t.settle();
        assert!(!t.has_lost(P0) && t.g.result.is_none(), "{why}");
        move_to(&mut t, angel, Zone::Exile);
        t.settle();
        assert_eq!(t.has_lost(P0), lasts, "{why}");
    }
}

/// The control for `darksteel_angel_protects_the_team_in_two_headed_giant`: without her, the
/// opposing team wins by Felidar Sovereign.
#[test]
fn an_opposing_team_wins_by_felidar_sovereign_without_darksteel_angel() {
    cr!("104.2b", "810.8a");
    for angel in [false, true] {
        let mut t = two_headed_giant();
        if angel {
            t.battlefield(P1, ANGEL);
        }
        t.battlefield(P2, "Felidar Sovereign");
        t.g.gain_life(P2, 30);
        t.g.run_until(10_000, |g| {
            g.result.is_some() || (g.turn.active == P2 && g.turn.step == Step::Draw)
        });
        let won = (!angel).then(|| GameResult::Win(vec![P2, P3]));
        assert_eq!(t.g.result, won);
    }
}

// --- Halves of rulings --------------------------------------------------------------------------

/// A permanent that's a creature and a planeswalker: the greater of its two excesses
/// (CR 120.10).
#[test]
fn violent_echoes_counts_the_greater_excess_of_a_creature_planeswalker() {
    cr!("120.10");
    ruling!(
        "Violent Echoes",
        "For a planeswalker, excess damage means damage in excess of the planeswalker's loyalty (the number of loyalty counters it has on it)."
    );
    supported("Karn, Silver Golem");
    // The Theorist, an artifact through Mycosynth Lattice, made a 4/4 artifact creature by
    // Karn's "{1}: Target noncreature artifact becomes an artifact creature with power and
    // toughness each equal to its mana value until end of turn." 6 damage: 2 too many for
    // the creature.
    for (n, excess) in [(1, 5), (3, 3), (4, 2), (5, 2), (9, 2)] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Mycosynth Lattice");
        let karn = t.battlefield(P0, "Karn, Silver Golem");
        let walker = t.battlefield(P1, "The Theorist, Jace Beleren");
        set_loyalty(&mut t, walker, n);
        t.lands(P0, "Wastes", 1);
        t.activate(P0, karn, 0, &[e(walker)]).unwrap();
        t.resolve_all();
        let o = t.obj(walker);
        assert!(o.is(CardType::Creature) && o.is(CardType::Planeswalker));
        assert_eq!(t.pt(walker), (4, 4));
        cast_resolve(&mut t, P0, "Violent Echoes", &[e(walker)]);
        assert!(!t.on_battlefield(walker));
        let j = jaces(&t, P0);
        assert_eq!(j.len(), 1, "loyalty {n}");
        assert_eq!(loyalty(&t, j[0]), excess, "loyalty {n}");
    }
}

/// Tam's Resistance: "Put a +1/+1 counter on up to one target creature. ... Empower Jace 4."
/// Without a target it resolves; with an illegal one it doesn't.
#[test]
fn tams_resistance_empowers_jace_unless_its_target_is_illegal() {
    cr!("608.2b", "115.6");
    ruling!(
        "Tam's Resistance",
        "If each target chosen is an illegal target as that spell or ability tries to resolve, it won't resolve. You won't empower Jace."
    );
    supported("Tam's Resistance");
    for (target, leaves) in [(false, false), (true, false), (true, true)] {
        let mut t = TestGame::new(2);
        let bears = t.battlefield(P0, "Grizzly Bears");
        t.lands(P0, "Forest", 2);
        let s = t.hand(P0, "Tam's Resistance");
        let targets = if target { vec![e(bears)] } else { vec![] };
        t.answer_targets(P0, &targets);
        t.cast(P0, s).go();
        if leaves {
            destroy(&mut t, bears);
        }
        t.resolve_all();
        let loyalties: Vec<_> = jaces(&t, P0).iter().map(|j| loyalty(&t, *j)).collect();
        assert_eq!(loyalties, if leaves { vec![] } else { vec![4] });
        if !leaves {
            assert_eq!(plus1(&t, bears) == 1, target);
        }
    }
}

/// "Until this card is cast from exile": a casting that's reversed isn't one, and a spell
/// that's countered was cast.
#[test]
fn emrakuls_land_keeps_its_ability_until_she_has_been_cast() {
    cr!("601.2i", "734.1");
    supported("Emrakul, the Exigent Doom");
    let mut t = TestGame::new(2);
    let emrakul = t.hand(P0, "Emrakul, the Exigent Doom");
    let forest = t.battlefield(P0, "Forest");
    add_mana(&mut t, P0, ManaType::C, 3);
    t.answer_targets(P0, &[e(forest)]);
    activate_containing(&mut t, P0, emrakul, "from your hand").unwrap();
    t.resolve_all();
    let abilities = |t: &TestGame| t.obj_now(forest).chars.abilities.len();
    assert_eq!(abilities(&t), 2);
    // The land's two mana don't pay {10}.
    let card = t.g.current(emrakul);
    assert!(t.cast(P0, card).try_go().is_err());
    assert_eq!((abilities(&t), t.zone(emrakul)), (2, Zone::Exile));
    assert!(!t.obj(forest).tapped);
    // With eight more they do.
    add_mana(&mut t, P0, ManaType::C, 8);
    let card = t.g.current(emrakul);
    let spell = t.cast(P0, card).go();
    assert_eq!(abilities(&t), 1);
    cast_resolve(&mut t, P1, "Cancel", &[e(spell)]);
    assert_eq!(t.zone(emrakul), Zone::Graveyard(P0));
    assert_eq!(abilities(&t), 1);
}

/// "'[This creature] enters with' abilities of the copied creature won't apply": a
/// planeswalker's loyalty counters come from such an ability (CR 306.5b). During its
/// controller's turn, Gideon Blackblade is a creature Hall of Echoes can copy.
#[test]
fn hall_of_echoes_as_a_planeswalker_has_no_loyalty() {
    cr!("306.5b", "704.5i");
    ruling!(
        "Hall of Echoes",
        "Because Hall of Echoes isn't entering the battlefield when it becomes a copy of the creature, any \"When [this creature] enters\" or \"[This creature] enters with\" abilities of the copied creature won't apply."
    );
    let mut t = TestGame::new(2);
    let gideon = t.battlefield(P0, "Gideon Blackblade");
    let hall = t.battlefield(P0, "Hall of Echoes");
    add_mana(&mut t, P0, ManaType::C, 5);
    t.answer_targets(P0, &[e(gideon)]);
    activate_containing(&mut t, P0, hall, "becomes a copy").unwrap();
    t.resolve_all();
    assert_eq!(t.zone(hall), Zone::Graveyard(P0));
    assert!(t.on_battlefield(gideon));
    assert_eq!(loyalty(&t, gideon), 4);
}

/// Another ability of the same permanent uses up its loyalty activation for the turn, too.
#[test]
fn way_of_the_pyromancers_ability_shares_the_permanents_one_activation() {
    cr!("606.3");
    ruling!(
        "Way of the Pyromancer",
        "only if no other loyalty abilities of this permanent have been activated this turn"
    );
    let mut t = TestGame::new(2);
    enter(&mut t, P0, "Way of the Pyromancer");
    t.resolve_all();
    let jace = jaces(&t, P0)[0];
    let other = t.battlefield(P0, "The Theorist, Jace Beleren");
    assert!(can_loyalty(&mut t, P0, jace, 1));
    use_loyalty(&mut t, P0, jace, -1, &[]);
    t.resolve_all();
    assert!(!can_loyalty(&mut t, P0, jace, 1));
    assert!(can_loyalty(&mut t, P0, other, 1));
}

/// The Forest that enters as the fifth doesn't make Roiling Canopy's ability trigger; the
/// next one does, once.
#[test]
fn roiling_canopy_doesnt_trigger_for_the_fifth_forest() {
    cr!("603.4");
    ruling!(
        "Roiling Canopy",
        "the ability won't trigger at all unless, at the time a Forest enters under your control, you control five or more Forests other than that new one"
    );
    let mut t = TestGame::new(2);
    let canopy = t.battlefield(P0, "Roiling Canopy");
    t.lands(P0, "Forest", 4);
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.answer_targets(P0, &[e(bears)]);
    enter(&mut t, P0, "Forest");
    assert!(abilities_from(&t, canopy).is_empty());
    enter(&mut t, P0, "Forest");
    assert_eq!(abilities_from(&t, canopy).len(), 1);
    t.resolve_all();
    assert_eq!(t.pt(bears), (5, 5));
}

/// The first step of casting a spell is to move it to the stack (CR 601.2a); its total cost
/// is determined after that. A creature that's bigger with fewer cards in its controller's
/// hand (Gathan Raiders, Carnage Interpreter) has grown by then, and the legal actions must
/// offer the spell at that cost.
#[test]
fn a_spell_is_offered_for_what_it_costs_once_its_card_has_left_the_hand() {
    cr!("601.2a", "601.2f");
    ruling!(
        "Orysa, Tide Choreographer",
        "The first step of casting a spell is to move it to the stack. If this causes the total toughness of creatures you control to change (perhaps because you control a creature whose toughness is determined by the number of cards in your hand), that new toughness will be used to determine whether or not the cost reduction from Orysa's first ability applies."
    );
    // The spell, a land and how many of them pay for it, the creatures, and how many other
    // cards are in hand.
    for (name, land, n, creatures, others) in [
        (
            "Ghalta the Immovable",
            "Plains",
            4,
            vec!["Gathan Raiders"],
            0,
        ),
        (
            "Ghalta the Unstoppable",
            "Forest",
            4,
            vec!["Gathan Raiders"],
            0,
        ),
        (
            "Ghalta, Primal Hunger",
            "Forest",
            7,
            vec!["Carnage Interpreter"],
            1,
        ),
        (
            "Orysa, Tide Choreographer",
            "Island",
            2,
            vec!["Gathan Raiders", "Serra Angel", "Grizzly Bears"],
            0,
        ),
    ] {
        for lands in [n - 1, n] {
            let mut t = TestGame::new(2);
            for c in &creatures {
                t.battlefield(P0, c);
            }
            let s = t.hand(P0, name);
            for _ in 0..others {
                t.hand(P0, "Darksteel Colossus");
            }
            t.lands(P0, land, lands);
            let listed = can_cast(&mut t, P0, s, CastMethod::Normal);
            assert_eq!(
                t.cast(P0, s).try_go().is_ok(),
                lands == n,
                "{name}, {lands}"
            );
            assert_eq!(listed, lands == n, "{name} listed with {lands} lands");
        }
    }
}

/// Bolt Bend: "This spell costs {3} less to cast if you control a creature with power 4 or
/// greater." With one other card in hand, Carnage Interpreter is 5/5.
#[test]
fn bolt_bend_is_offered_for_one_mana_with_carnage_interpreter() {
    cr!("601.2a", "601.2f");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Carnage Interpreter");
    let bend = t.hand(P0, "Bolt Bend");
    t.hand(P0, "Darksteel Colossus");
    t.lands(P0, "Mountain", 1);
    let bolt = cast_new(&mut t, P1, "Lightning Bolt", &[P0.into()]);
    let listed = can_cast(&mut t, P0, bend, CastMethod::Normal);
    t.cast(P0, bend).target(e(bolt)).go();
    assert!(listed);
}

/// Targets are chosen after the card has moved, too (CR 601.2c).
#[test]
fn a_spell_is_offered_for_a_target_that_becomes_legal_as_its_card_leaves_the_hand() {
    cr!("601.2a", "601.2c");
    // Reprisal ("Destroy target creature with power 4 or greater."), the last card in hand,
    // and Guul Draz Specter ("gets +3/+3 as long as an opponent has no cards in hand").
    // Defeat ("Destroy target creature with power 2 or less."), one of three, and Adamaro,
    // First to Desire (the number of cards in the hand of the opponent with the most).
    for (spell, land, others, creature) in [
        ("Reprisal", "Plains", 0, "Guul Draz Specter"),
        ("Defeat", "Swamp", 2, "Adamaro, First to Desire"),
    ] {
        let mut t = TestGame::new(2);
        let c = t.battlefield(P1, creature);
        let s = t.hand(P0, spell);
        for _ in 0..others {
            t.hand(P0, "Darksteel Colossus");
        }
        t.lands(P0, land, 2);
        let listed = can_cast(&mut t, P0, s, CastMethod::Normal);
        t.cast(P0, s).target(e(c)).go();
        t.resolve_all();
        assert!(!t.on_battlefield(c), "{creature}");
        assert!(listed, "{spell} listed");
    }
}

/// Avatar of Will: "If an opponent has no cards in hand, this spell costs {6} less to cast."
/// Cast from an opponent's hand with Sen Triplets, its last card, it isn't in that hand as
/// its cost is determined.
#[test]
fn avatar_of_will_doesnt_count_itself_in_an_opponents_hand() {
    cr!("601.2a", "601.2f");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Sen Triplets");
    let avatar = t.hand(P1, "Avatar of Will");
    t.advance_to(P0, Step::Upkeep);
    t.answer_targets(P0, &[Entity::Player(P1)]);
    t.resolve_all();
    t.advance_to(P0, Step::PrecombatMain);
    let avatar = t.g.current(avatar);
    let hand = t.g.player(P1).hand.clone();
    for c in hand.into_iter().filter(|c| *c != avatar) {
        move_to(&mut t, c, Zone::Library(P1));
    }
    t.lands(P0, "Island", 2);
    let listed = can_cast(&mut t, P0, avatar, CastMethod::Normal);
    t.cast(P0, avatar).go();
    assert!(listed);
}

/// Leonardo, Sewer Samurai: "During your turn, you may cast creature spells with power or
/// toughness 1 or less from your graveyard." It's the resulting spell that must have that
/// power (CR 406.3b says so of cards in exile; Thundermane Dragon's ruling, "if the resulting
/// spell is a creature spell with power 4 or greater"), and on the stack Boneyard Wurm and
/// Tarmogoyf don't count themselves.
#[test]
fn a_permission_for_small_creature_spells_judges_the_resulting_spell() {
    cr!("601.2a", "601.3", "604.3");
    interp!("permission-judges-defined-power-on-the-stack");
    for (card, others, pt) in [
        ("Boneyard Wurm", vec![], Some((0, 0))),
        ("Boneyard Wurm", vec!["Grizzly Bears"], Some((1, 1))),
        ("Boneyard Wurm", vec!["Grizzly Bears", "Hill Giant"], None),
        ("Tarmogoyf", vec!["Island"], Some((1, 2))),
        ("Tarmogoyf", vec!["Island", "Grizzly Bears"], None),
    ] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Leonardo, Sewer Samurai");
        let c = t.graveyard(P0, card);
        for o in &others {
            t.graveyard(P0, o);
        }
        t.lands(P0, "Forest", 2);
        let listed = can_cast(&mut t, P0, c, CastMethod::Normal);
        assert_eq!(listed, pt.is_some(), "{card} with {others:?}");
        let spell = t.cast(P0, c).try_go().ok().map(|s| t.pt(s));
        assert_eq!(spell, pt, "{card} with {others:?}");
    }
}

/// "Cast this spell only if you have one or fewer cards in hand": with two, a rule or effect
/// prohibits beginning to cast it (CR 601.3), though the hand has one card once it's on the
/// stack. (No printed card has such a restriction.)
#[test]
fn a_restriction_holds_as_casting_begins_as_well_as_once_proposed() {
    cr!("601.3", "601.2e");
    let imp = custom_card(
        "Last Resort Imp",
        "Creature — Imp",
        "{B}",
        Some((2, 2)),
        "Cast this spell only if you have one or fewer cards in hand.",
    );
    for others in [0, 1, 2] {
        let mut t = TestGame::new(2);
        let c = t.custom(P0, imp.clone(), Zone::Hand(P0));
        for _ in 0..others {
            t.hand(P0, "Forest");
        }
        add_mana(&mut t, P0, ManaType::B, 1);
        let listed = can_cast(&mut t, P0, c, CastMethod::Normal);
        assert_eq!(listed, others == 0, "{others} others");
        assert_eq!(
            t.cast(P0, c).try_go().is_ok(),
            others == 0,
            "{others} others"
        );
    }
}

/// What a copy effect's "except ..." says is part of the token's copiable values (CR 707.9b),
/// so of the characteristics it's created with (CR 701.7a), unlike an effect such as Mycosynth
/// Lattice's (CR 701.7b): "if one or more [kind of] tokens would be created" must see it.
#[test]
fn a_copys_exceptions_are_part_of_what_the_token_is_created_as() {
    cr!("701.7a", "701.7b", "707.9b");
    ruling!(
        "Saheeli Rai",
        "The token is an artifact in addition to its other types. This is a copiable value of the token that other effects may copy."
    );
    // "a copy of target artifact or creature you control, except it's an artifact in addition
    // to its other types"
    let saheeli: fn(&mut TestGame) = |t| {
        let giant = t.battlefield(P0, "Hill Giant");
        let saheeli = t.battlefield(P0, "Saheeli Rai");
        set_loyalty(t, saheeli, 3);
        use_loyalty(t, P0, saheeli, -2, &[e(giant)]);
        t.resolve_all();
    };
    // "a copy of target noncreature artifact you control, except its name is Mishra's Warform
    // and it's a 4/4 Construct artifact creature in addition to its other types"
    let mishra: fn(&mut TestGame) = |t| {
        t.battlefield(P0, "Mishra, Eminent One");
        let ring = t.battlefield(P0, "Sol Ring");
        t.answer_targets(P0, &[e(ring)]);
        t.advance_to(P0, Step::BeginningOfCombat);
        t.resolve_all();
    };
    // "a copy of that card, except it's an enchantment and loses all other card types"
    let myrkul: fn(&mut TestGame) = |t| {
        t.battlefield(P0, "Myrkul, Lord of Bones");
        let dies = t.battlefield(P0, "Ornithopter");
        t.answer_yes(P0, true);
        t.g.destroy(dies, None);
        t.resolve_all();
    };
    // "a copy of that creature, except it's a Food artifact with [...] and it loses all other
    // card types"
    let shelob: fn(&mut TestGame) = |t| {
        t.battlefield(P0, "Shelob, Child of Ungoliant");
        let spider = t.battlefield(P0, "Giant Spider");
        let giant = t.battlefield(P1, "Hill Giant");
        t.g.deal_damage(spider, e(giant), 1, false);
        t.g.flush_events();
        t.resolve_all();
    };
    type Play = fn(&mut TestGame);
    let cases: [(&str, Play, &[&str]); 8] = [
        // Artifact tokens.
        ("Draconic Visitor", saheeli, &["Dragon Token"]),
        (
            "Stridehangar Automaton",
            saheeli,
            &["Hill Giant", "Thopter Token"],
        ),
        ("Draconic Visitor", myrkul, &["Ornithopter"]),
        // Creature tokens.
        ("Divine Visitation", mishra, &["Angel Token"]),
        (
            "Queen Allenal of Ruadach",
            mishra,
            &["Mishra's Warform", "Soldier Token"],
        ),
        ("Divine Visitation", myrkul, &["Ornithopter"]),
        ("Queen Allenal of Ruadach", myrkul, &["Ornithopter"]),
        // Food tokens.
        (
            "Academy Manufactor",
            shelob,
            &["Clue Token", "Food Token", "Treasure Token"],
        ),
    ];
    let mut wrong = Vec::new();
    for (replacer, play, expected) in cases {
        let mut t = TestGame::new(2);
        t.battlefield(P0, replacer);
        play(&mut t);
        let mut made: Vec<String> = tokens(&t, P0)
            .into_iter()
            .map(|id| t.obj(id).chars.name.to_string())
            .collect();
        made.sort();
        if made != expected {
            wrong.push(format!("{replacer}: {made:?} instead of {expected:?}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// "Those tokens plus an additional Thopter token are created instead": the modified event is
/// one creation of two kinds of tokens, and another effect that adds a token gets one
/// opportunity to affect it (CR 614.5), as with Bestial Menace's three kinds; so do the
/// three kinds Academy Manufactor makes of one.
#[test]
fn a_second_effect_that_adds_a_token_adds_one_to_the_whole_creation() {
    cr!("614.5", "616.1f", "616.2");
    interp!("for-each-tokens-counters-life-one-event");
    let cases: [([&str; 2], &[&str]); 4] = [
        (
            ["Stridehangar Automaton", "Stridehangar Automaton"],
            &["Clue Token", "Thopter Token", "Thopter Token"],
        ),
        (
            ["Worldwalker Helm", "Stridehangar Automaton"],
            &["Clue Token", "Map Token", "Thopter Token"],
        ),
        (
            ["Peregrin Took", "Stridehangar Automaton"],
            &["Clue Token", "Food Token", "Thopter Token"],
        ),
        (
            ["Academy Manufactor", "Stridehangar Automaton"],
            &[
                "Clue Token",
                "Food Token",
                "Thopter Token",
                "Treasure Token",
            ],
        ),
    ];
    let mut wrong = Vec::new();
    for (effects, expected) in cases {
        // Whichever is applied first.
        for first in [0, 1] {
            let mut t = TestGame::new(2);
            for name in effects {
                t.battlefield(P0, name);
            }
            t.answer(P0, DecisionKind::Replacement, Answer::Index(first));
            enter(&mut t, P0, "Thraben Inspector");
            t.resolve_all();
            let mut made: Vec<String> = tokens(&t, P0)
                .into_iter()
                .map(|id| t.obj(id).chars.name.to_string())
                .collect();
            made.sort();
            if made != expected {
                wrong.push(format!("{effects:?}, {first}: {made:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Xorn: "... instead create those tokens plus an additional Treasure token." The additional
/// one is the predefined token (CR 111.10a), whatever else the others are: with Vraska's 1/1
/// Sculpture Treasure, an ordinary Treasure.
#[test]
fn an_additional_treasure_token_is_an_ordinary_one() {
    cr!("111.10", "111.10a", "614.1a");
    for adder in ["Xorn", "Jolene, the Plunder Queen"] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, adder);
        t.battlefield(P0, "Vraska, Soul of Stone");
        cast_resolve(&mut t, P0, "Divination", &[]);
        let treasures: Vec<bool> = tokens(&t, P0)
            .into_iter()
            .filter(|id| t.obj(*id).chars.has_subtype("Treasure"))
            .map(|id| t.obj(id).is(CardType::Creature))
            .collect();
        assert_eq!(treasures.len(), 2, "{adder}");
        let creatures = treasures.iter().filter(|c| **c).count();
        assert_eq!(
            creatures, 1,
            "{adder}: one Sculpture and one ordinary Treasure"
        );
    }
}
