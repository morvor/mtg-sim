//! The cards of `libraries_7.rs` in situations that say more about them (the item's review):
//! players who can't draw, cast or be targeted, or who have left the game; permanents that
//! changed hands or are gone; cards with two faces or an Adventure; replacement effects that
//! redirect a card; copies of the cards' own abilities.

use super::libraries_7::*;
use super::structure_seed_common::declare;
use mtg_engine::ability::{Ability, AbilityKind};
use mtg_engine::cases;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::events::MoveCause;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::CardType;
use mtg_engine::zones::{can_see_in_library, may_look};
use mtg_engine::*;

const P1P1: &str = "+1/+1";

/// `p` controls the permanent from now on.
fn steal(t: &mut TestGame, o: ObjectId, p: PlayerId) {
    t.g.objects[o.0 as usize].base_controller = p;
    t.g.dirty = true;
    t.g.recompute();
    assert_eq!(t.obj_now(o).controller, p);
}

/// Leaves only the top `n` cards of `p`'s library.
fn cut_library(t: &mut TestGame, p: PlayerId, n: usize) {
    let all = std::mem::take(&mut t.g.players[p.idx()].library);
    let from = all.len().saturating_sub(n);
    for (i, o) in all.into_iter().enumerate() {
        if i >= from {
            t.g.players[p.idx()].library.push(o);
        } else {
            t.g.objects[o.0 as usize].zone = Zone::Nowhere;
        }
    }
}

/// Resolves the top object of the stack, and puts what triggered on it.
fn resolve_one(t: &mut TestGame) {
    t.settle();
    t.g.resolve_top();
    t.g.settle();
}

fn untapped_lands(t: &TestGame, p: PlayerId) -> usize {
    t.g.permanents()
        .filter(|o| o.controller == p && o.is(CardType::Land) && !o.tapped)
        .count()
}

// --- Spells cast for free -------------------------------------------------------------

/// The one who casts a spell for free because of `by`, P0's: P1 with these two, else P0.
fn caster(by: &str) -> PlayerId {
    match by {
        "Cmdr. Troi, Outgoing Empath" | "Itazura, Lingering Wick" => P1,
        _ => P0,
    }
}

/// They cast `spell` at `at`, with mana to spare, choosing its second way to be cast (if
/// asked) and X = 3; everything resolves. How much of their mana they spent.
fn cast_for_free(t: &mut TestGame, by: &str, spell: &str, at: Entity) -> usize {
    let p = caster(by);
    rich(t, P0);
    rich(t, P1);
    match by {
        "Kuroki, Thief of Talents" => {
            let c = t.hand(P1, spell);
            kuroki(t, true);
            t.answer_choose(P0, &[c.into()]);
        }
        "Cmdr. Troi, Outgoing Empath" => {}
        "Itazura, Lingering Wick" => {
            let [c, ..] = itazura(t, [spell, "Forest", "Forest"], [5, 0]);
            t.answer_choose_moved(P1, &[c.into()]);
        }
        "Brazen Bluff" => {
            let c = t.hand(P0, spell);
            bluff(t, false);
            t.answer_choose(P0, &[c.into()]);
        }
        "The Ur-Sphinx" => {
            let c = t.library_top(P1, spell);
            let ur = t.battlefield(P0, by);
            t.answer_choose_moved(P0, &[c.into()]);
            declare(t, &[(ur, P1.into())]);
            t.advance_to_step(Step::DeclareAttackers);
        }
        _ => unreachable!("{by}"),
    }
    t.settle();
    t.answer(p, DecisionKind::Option, Answer::Index(1));
    t.answer(p, DecisionKind::X, Answer::Number(3));
    let before = untapped_lands(t, p);
    if by == "Cmdr. Troi, Outgoing Empath" {
        let c = t.hand(P1, spell);
        troi(t, Some(c), &[at], &[]);
    } else {
        t.answer_targets(p, &[at]);
    }
    t.resolve_all();
    before - untapped_lands(t, p)
}

#[test]
fn a_spell_cast_for_free_has_no_other_cost_to_choose_and_x_is_zero() {
    cr!("118.9a", "107.3b", "608.2g");
    release_note!("Itazura, Lingering Wick", "ff6f5ca9");
    ruling!(
        "Cmdr. Troi, Outgoing Empath",
        "A player who casts a spell \"without paying its mana cost\" can't pay any alternative costs."
    );
    ruling!(
        "Brazen Bluff",
        "If you cast a spell \"without paying its mana cost,\" you can't pay any alternative costs."
    );
    ruling!(
        "Brazen Bluff",
        "If the spell you cast has {X} in its mana cost, you must choose 0 as the value of X when casting it without paying its mana cost."
    );
    ruling!(
        "The Ur-Sphinx",
        "If you cast a spell \"without paying its mana cost,\" you can't choose to cast it for any alternative costs."
    );
    for by in [
        "Kuroki, Thief of Talents",
        "Cmdr. Troi, Outgoing Empath",
        "Itazura, Lingering Wick",
        "Brazen Bluff",
        "The Ur-Sphinx",
    ] {
        // Vandalblast: overloaded for {4}{R} it would destroy both.
        let mut t = TestGame::new(3);
        let rings = [t.battlefield(P2, "Sol Ring"), t.battlefield(P2, "Sol Ring")];
        let spent = cast_for_free(&mut t, by, "Vandalblast", rings[0].into());
        assert_eq!(rings.map(|r| t.on_battlefield(r)), [false, true], "{by}");
        assert_eq!(spent, 0, "{by}");
        let mut t = TestGame::new(3);
        let life = t.life(P2);
        let spent = cast_for_free(&mut t, by, "Blaze", P2.into());
        assert_eq!(t.life(P2), life, "{by}: X is 0");
        assert_eq!(spent, 0, "{by}");
    }
    // Q's copy isn't free, so it can be overloaded.
    let mut t = TestGame::new(3);
    let rings = [t.battlefield(P2, "Sol Ring"), t.battlefield(P2, "Sol Ring")];
    let blast = q_exiles(&mut t, "Vandalblast");
    rich(&mut t, P0);
    t.hand(P0, "Grizzly Bears");
    assert!(activate(&mut t, P0, blast, &[]));
    let before = untapped_lands(&t, P0);
    t.answer_yes(P0, true);
    t.answer(P0, DecisionKind::Option, Answer::Index(1));
    t.resolve_all();
    assert_eq!(rings.map(|r| t.on_battlefield(r)), [false, false]);
    assert_eq!(before - untapped_lands(&t, P0), 5);
}

#[test]
fn a_land_card_with_an_adventure_is_one_of_the_spells() {
    cr!("716.3a", "716.3d", "601.3e");
    ruling!(
        "Midgar, City of Mako // Reactor Raid",
        "Effects that allow you to cast a spell for an alternative cost or without paying its mana cost may allow you to apply those to the Adventure."
    );
    const MIDGAR: &str = "Midgar, City of Mako // Reactor Raid";
    for by in [
        "Kuroki, Thief of Talents",
        "Cmdr. Troi, Outgoing Empath",
        "Itazura, Lingering Wick",
        "Brazen Bluff",
        "The Ur-Sphinx",
    ] {
        let mut t = TestGame::new(3);
        assert_eq!(cast_for_free(&mut t, by, MIDGAR, P2.into()), 0);
        // The one who cast it may play the land from exile, whoever owns it.
        let midgar = find_all(&t, MIDGAR, Zone::Exile);
        assert_eq!(midgar.len(), 1, "{by}\n{}", t.dump_log());
        let p = caster(by);
        t.set_step(p, Step::PrecombatMain);
        t.play_land(p, midgar[0]).unwrap();
        assert_eq!(t.obj_now(midgar[0]).controller, p, "{by}");
    }
}

#[test]
fn a_player_who_cant_cast_another_spell_casts_none() {
    cr!("601.3", "609.3", "608.2c");
    // "Each player can't cast more than one spell each turn."
    // Troi: they don't cast, so you draw.
    let mut t = TestGame::new(3);
    t.battlefield(P2, "Rule of Law");
    t.set_step(P1, Step::Upkeep);
    casts(&mut t, P1, "Shock", Some(P2.into()));
    t.resolve_all();
    let bolt = t.hand(P1, "Lightning Bolt");
    let hand = t.hand_size(P0);
    troi(&mut t, Some(bolt), &[P0.into()], &[]);
    assert_eq!(t.stack_len(), 0);
    assert_eq!(t.hand_size(P0), hand + 1);
    assert_eq!(t.zone(bolt), Zone::Hand(P1));
    // Brazen Bluff was P0's one spell.
    let mut t = TestGame::new(3);
    t.battlefield(P2, "Rule of Law");
    let ring = t.hand(P0, "Sol Ring");
    let spell = bluff(&mut t, false);
    t.answer_choose(P0, &[ring.into()]);
    t.resolve();
    assert_eq!(t.zone(ring), Zone::Hand(P0));
    assert_eq!(t.zone(spell), Zone::Stack);
}

#[test]
fn only_a_spell_from_the_casters_own_hand_gets_past_drannith_magistrate() {
    cr!("101.2", "601.3");
    ruling!(
        "Drannith Magistrate",
        "If an effect says that an opponent may cast a spell from anywhere other than their hand, Drannith Magistrate's restriction overrules that permission."
    );
    for (by, allowed) in [
        ("Cmdr. Troi, Outgoing Empath", true),
        ("Brazen Bluff", true),
        ("Kuroki, Thief of Talents", false), // P1's hand isn't P0's
        ("Itazura, Lingering Wick", false),
        ("The Ur-Sphinx", false),
    ] {
        let mut t = TestGame::new(3);
        t.battlefield(P2, "Drannith Magistrate");
        cast_for_free(&mut t, by, "Lightning Bolt", P2.into());
        assert_eq!(t.life(P2) < 20, allowed, "{by}\n{}", t.dump_log());
    }
}

// --- Kuroki, Thief of Talents ---------------------------------------------------------

#[test]
fn kurokis_opponent_who_cant_draw_four_cards_cant_choose_to() {
    cr!("121.2b", "121.3");
    // "Each opponent can't draw more than one card each turn.", "Players can't draw cards."
    for card in ["Narset, Parter of Veils", "Omen Machine"] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, card);
        let k = kuroki(&mut t, true);
        let hand = t.hand_size(P1);
        t.resolve_all();
        assert_eq!(t.hand_size(P1), hand, "{card}");
        assert_eq!(t.counters(k, P1P1), 2, "{card}");
        let asks = asked(&t, P1, |d| matches!(d, Decision::YesNo { .. }));
        assert_eq!(asks, 0, "{card}");
    }
}

#[test]
fn kurokis_opponent_is_told_what_drawing_four_leads_to() {
    cr!("608.2c", "608.2d");
    let mut t = TestGame::new(2);
    kuroki(&mut t, true);
    t.resolve_all();
    let asked: Vec<String> = t
        .asked()
        .into_iter()
        .filter_map(|(p, d)| match d {
            Decision::YesNo { prompt, .. } if p == P1 => Some(prompt),
            _ => None,
        })
        .collect();
    assert_eq!(asked.len(), 1, "{asked:?}");
    assert!(
        asked[0].contains("If you do, P0 looks at your hand, then P0 casts"),
        "{asked:?}"
    );
}

#[test]
fn a_creature_kuroki_casts_from_a_hand_is_yours_until_its_owner_leaves() {
    cr!("608.3a", "800.4a");
    let mut t = TestGame::new(3);
    let giant = t.hand(P1, "Hill Giant");
    kuroki(&mut t, true);
    t.answer_choose(P0, &[giant.into()]);
    t.resolve_all();
    assert!(t.on_battlefield(giant));
    assert_eq!(t.obj_now(giant).controller, P0);
    assert_eq!(t.obj_now(giant).owner, P1);
    t.g.lose_game(P1);
    t.settle();
    assert!(!t.on_battlefield(giant));
}

// --- Jhoira, Weatherlight Corsair -----------------------------------------------------

#[test]
fn jhoira_corsair_loses_life_for_the_permanent_not_the_card() {
    cr!("608.2h", "202.3b", "609.3");
    // Phyrexian Metamorph ({3}{U/P}) enters as a copy of Sol Ring ({1}).
    let mut t = TestGame::new(2);
    let ring = t.battlefield(P0, "Sol Ring");
    let metamorph = t.library_top(P1, "Phyrexian Metamorph");
    t.answer_targets(P0, &[P1.into()]);
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[ring.into()]);
    t.enter(P0, "Jhoira, Weatherlight Corsair");
    t.resolve_all();
    assert_eq!(t.obj_now(metamorph).chars.name, "Sol Ring");
    assert_eq!(t.life(P0), 19);
    // "Creature cards in graveyards and libraries can't enter the battlefield.": no
    // permanent, so no life lost; the card stays where it is and the rest go under it.
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Grafdigger's Cage");
    let golem = t.library_top(P1, "Hexplate Golem");
    let bears = t.library_top(P1, "Grizzly Bears");
    t.answer_targets(P0, &[P1.into()]);
    t.enter(P0, "Jhoira, Weatherlight Corsair");
    t.resolve_all();
    assert_eq!(t.life(P0), 20);
    let library = &t.g.player(P1).library;
    assert_eq!(library.last(), Some(&t.g.current(golem)));
    assert_eq!(library.first(), Some(&t.g.current(bears)));
}

// --- Dack Fayden, Helping Hand --------------------------------------------------------

#[test]
fn dack_counts_the_opponents_still_in_the_game() {
    cr!("104.5", "800.4a");
    let mut t = TestGame::new(4);
    let c = ["Glory Seeker", "Grizzly Bears", "Hill Giant"].map(|n| t.library_top(P0, n));
    t.g.lose_game(P3);
    t.settle();
    t.enter(P0, "Dack Fayden, Helping Hand");
    t.resolve_all();
    // Two opponents: the top two creature cards.
    assert_eq!(t.zone(c[0]), Zone::Library(P0));
    let mut who = [c[1], c[2]].map(|x| t.obj_now(x).controller);
    who.sort();
    assert_eq!(who, [P1, P2]);
}

#[test]
fn dacks_ability_is_its_controllers_whoever_takes_dack() {
    cr!("113.8", "113.7a", "800.4a", "701.15b");
    let mut t = TestGame::new(3);
    let c = ["Grizzly Bears", "Hill Giant"].map(|n| t.library_top(P0, n));
    let dack = t.enter(P0, "Dack Fayden, Helping Hand");
    t.settle();
    steal(&mut t, dack, P1);
    t.resolve_all();
    let mut who = c.map(|x| t.obj_now(x).controller);
    who.sort();
    assert_eq!(who, [P1, P2], "P0's opponents");
    // They stay with them, and goaded by P0, when Dack is gone; not when P0 is.
    let dack = t.g.current(dack);
    casts(&mut t, P2, "Murder", Some(dack.into()));
    t.resolve_all();
    assert_eq!(t.zone(dack), Zone::Graveyard(P0));
    for x in c {
        assert!(t.on_battlefield(x) && t.obj_now(x).controller != P0);
        assert_eq!(t.g.goaders(t.g.current(x)), vec![P0]);
    }
    t.g.lose_game(P0);
    t.settle();
    assert!(c.iter().all(|x| !t.on_battlefield(*x)), "P0 owns them");
}

// --- The Ur-Sphinx --------------------------------------------------------------------

#[test]
fn the_ur_sphinx_casts_milled_cards_from_wherever_they_went() {
    cr!("701.17c", "608.2h", "614.1a");
    // "If a card would be put into a graveyard from anywhere, exile it instead." (P0's);
    // "If a card would be put into an opponent's graveyard ..." (P0's).
    for card in ["Rest in Peace", "Leyline of the Void"] {
        let mut t = TestGame::new(3);
        t.battlefield(P0, card);
        let theirs = [P1, P2].map(|p| t.library_top(p, "Grizzly Bears"));
        let ur = t.battlefield(P0, "The Ur-Sphinx");
        for c in theirs {
            t.answer_choose_moved(P0, &[c.into()]);
        }
        declare(&mut t, &[(ur, P1.into())]);
        t.advance_to_step(Step::DeclareAttackers);
        t.resolve_all();
        for c in theirs {
            assert!(t.on_battlefield(c), "{card}");
            assert_eq!(t.obj_now(c).controller, P0);
        }
    }
}

/// A card that can't be cast now isn't offered (Dispel: "Counter target instant spell."), but it is
/// once it can be; and one whose casting is reversed isn't the player's one card.
#[test]
fn the_ur_sphinx_tries_another_card_when_one_cant_be_cast() {
    cr!("608.2g", "601.2c", "601.2h", "734.1");
    interp!("one-card-each-player-milled-cast-one-at-a-time");
    let milled = || {
        let mut t = TestGame::new(3);
        cut_library(&mut t, P0, 0);
        // Two Sphinxes, two cards each.
        let sphinxes = ["The Ur-Sphinx", "Goliath Sphinx"].map(|n| t.battlefield(P0, n));
        let theirs = ["Dispel", "Grizzly Bears"].map(|n| t.library_top(P1, n));
        let others = ["Lightning Bolt", "Shock"].map(|n| t.library_top(P2, n));
        declare(&mut t, &sphinxes.map(|s| (s, P1.into())));
        t.advance_to_step(Step::DeclareAttackers);
        t.settle();
        (t, theirs, others)
    };
    // The cards P0 could choose each time.
    let offered = |t: &TestGame, from: usize| -> Vec<Vec<String>> {
        let asked = t.asked().split_off(from).into_iter();
        let cards = |v: Vec<Entity>| {
            let name = |e: Entity| t.g.obj(e.object().unwrap()).chars.name.to_string();
            let mut names: Vec<String> = v.into_iter().map(name).collect();
            names.sort();
            names
        };
        asked
            .filter_map(|(_, d)| match d {
                Decision::ChooseEntities { candidates, .. } => Some(cards(candidates)),
                _ => None,
            })
            .collect()
    };
    // The Bears, then a card of P2's: the Bolt, but aimed at Terror of the Peaks ("Spells your
    // opponents cast that target this creature cost an additional 3 life to cast"), and P0 has
    // 2 life. So it isn't cast, and the Shock may be.
    let (mut t, [dispel, bears], [bolt, shock]) = milled();
    let terror = t.battlefield(P1, "Terror of the Peaks");
    t.g.players[0].life = 2;
    for (card, target) in [
        (bears, None),
        (bolt, Some(terror.into())),
        (shock, Some(P1.into())),
    ] {
        t.answer_choose_moved(P0, &[card.into()]);
        if let Some(target) = target {
            t.answer_targets(P0, &[target]);
        }
    }
    let from = t.asked().len();
    resolve_one(&mut t);
    assert_eq!(
        offered(&t, from),
        [
            vec!["Grizzly Bears", "Lightning Bolt", "Shock"],
            vec!["Lightning Bolt", "Shock"],
            vec!["Shock"],
        ]
    );
    assert_eq!(t.zone(dispel), Zone::Graveyard(P1));
    assert_eq!(t.zone(bears), Zone::Stack);
    assert_eq!(t.zone(bolt), Zone::Graveyard(P2));
    assert_eq!(t.zone(shock), Zone::Stack);
    // The Bolt first: now the Dispel can be cast, to counter it, instead of the Bears.
    let (mut t, [dispel, bears], [bolt, shock]) = milled();
    t.answer_choose_moved(P0, &[bolt.into()]);
    t.answer_targets(P0, &[P1.into()]);
    t.answer_choose_moved(P0, &[dispel.into()]);
    let from = t.asked().len();
    resolve_one(&mut t);
    assert_eq!(
        offered(&t, from),
        [
            vec!["Grizzly Bears", "Lightning Bolt", "Shock"],
            vec!["Dispel", "Grizzly Bears"],
        ]
    );
    assert_eq!(t.zone(bears), Zone::Graveyard(P1));
    assert_eq!(t.zone(shock), Zone::Graveyard(P2));
    assert_eq!(t.stack_len(), 2);
    resolve_one(&mut t);
    assert_eq!(t.zone(bolt), Zone::Graveyard(P2), "countered");
    assert_eq!(t.life(P1), 20);
}

#[test]
fn a_copy_of_the_ur_sphinxs_trigger_mills_again_and_offers_what_it_milled() {
    cr!("707.10", "701.17a");
    let mut t = TestGame::new(2);
    let c = ["Grizzly Bears", "Hill Giant"].map(|n| t.library_top(P1, n));
    let resonator = t.battlefield(P0, "Strionic Resonator");
    t.lands(P0, "Island", 2);
    let ur = t.battlefield(P0, "The Ur-Sphinx");
    declare(&mut t, &[(ur, P1.into())]);
    t.advance_to_step(Step::DeclareAttackers);
    t.settle();
    let trigger = *t.g.stack.last().unwrap();
    assert!(activate(&mut t, P0, resonator, &[trigger.into()]));
    t.resolve();
    // The copy: one card each, the Giant for P1; it isn't cast.
    t.answer_choose_moved(P0, &[]);
    resolve_one(&mut t);
    assert_eq!(
        c.map(|x| t.zone(x)),
        [Zone::Library(P1), Zone::Graveyard(P1)]
    );
    // The original: the Bears. The Giant, milled by the other one, can't be chosen.
    t.clear_answers();
    t.answer_choose_moved(P0, &[c[1].into()]);
    resolve_one(&mut t);
    assert_eq!(c.map(|x| t.zone(x)), [Zone::Graveyard(P1); 2]);
    assert_eq!(t.stack_len(), 0);
}

// --- Itazura, Lingering Wick ----------------------------------------------------------

#[test]
fn itazuras_victim_casts_the_spell_before_losing_the_game() {
    cr!("608.2c", "704.3", "800.4a");
    let mut t = TestGame::new(3);
    let [giant, bears, _] = itazura(&mut t, ["Hill Giant", "Grizzly Bears", "Forest"], [40, 3]);
    t.answer_choose(P0, &[P1.into()]);
    t.answer_choose_moved(P1, &[giant.into()]);
    t.answer_choose_moved(P0, &[bears.into()]);
    t.settle();
    t.g.resolve_top();
    assert_eq!(t.life(P1), -20);
    assert_eq!(t.zone(giant), Zone::Stack);
    assert_eq!(t.zone(bears), Zone::Hand(P0));
    // They leave, and the spell they control but don't own is exiled.
    t.g.settle();
    assert!(t.has_lost(P1));
    assert_eq!(t.zone(giant), Zone::Exile);
    assert_eq!(t.life(P2), 20);
}

#[test]
fn itazura_deals_its_damage_after_it_has_died_and_with_few_cards() {
    cr!("608.2h", "609.3");
    for cards in [2, 0] {
        let mut t = TestGame::new(3);
        cut_library(&mut t, P0, 0);
        let i = t.battlefield(P0, "Itazura, Lingering Wick");
        for _ in 0..cards {
            t.library_top(P0, "Forest");
        }
        t.advance_to(P2, Step::End);
        t.answer(P1, DecisionKind::Number, Answer::Number(2));
        t.answer(P2, DecisionKind::Number, Answer::Number(4));
        t.advance_to(P0, Step::Upkeep);
        t.settle();
        casts(&mut t, P1, "Murder", Some(i.into()));
        t.resolve();
        assert_eq!(t.zone(i), Zone::Graveyard(P0));
        resolve_one(&mut t);
        assert_eq!([P0, P1, P2].map(|p| t.life(p)), [20, 20, 16]);
        // One of the cards (if any) is put into your hand; the other stays exiled.
        assert_eq!(find_all(&t, "Forest", Zone::Exile).len(), cards / 2);
        assert_eq!(t.hand_size(P0), cards / 2);
    }
}

// --- Vulcan Mind-Meld -----------------------------------------------------------------

#[test]
fn vulcan_mind_melds_cards_after_a_player_leaves() {
    cr!("800.4a", "406.3");
    let meld = || {
        let mut t = TestGame::new(3);
        let mine = t.library_top(P0, "Forest");
        let theirs = t.library_top(P1, "Hill Giant");
        casts(&mut t, P0, "Vulcan Mind-Meld", Some(P1.into()));
        t.resolve_all();
        let c = [mine, theirs].map(|c| t.g.current(c));
        (t, c)
    };
    // P1 plays P0's land on their turn. It stays theirs, and P0's when P1 leaves.
    let (mut t, [mine, theirs]) = meld();
    t.set_step(P1, Step::PrecombatMain);
    t.play_land(P1, mine).unwrap();
    assert_eq!(t.obj_now(mine).controller, P1);
    assert_eq!(t.obj_now(mine).owner, P0);
    t.g.lose_game(P1);
    t.settle();
    assert_eq!(t.zone(mine), Zone::Exile);
    assert!(!matches!(t.zone(theirs), Zone::Exile), "it left with P1");
    // P0 leaves: nobody can look at P1's card any more.
    let (mut t, [mine, theirs]) = meld();
    t.g.lose_game(P0);
    t.settle();
    assert!(!matches!(t.zone(mine), Zone::Exile));
    assert_eq!(t.zone(theirs), Zone::Exile);
    assert_eq!([P1, P2].map(|p| may_look(&t.g, p, theirs)), [false; 2]);
}

// --- Mohiam, Imperial Truthsayer ------------------------------------------------------

/// Mohiam's end step ability, paid for; the reflexive ability is aimed at `targets`.
fn mohiam(t: &mut TestGame, targets: &[Entity]) {
    t.battlefield(P0, "Mohiam, Imperial Truthsayer");
    t.lands(P0, "Swamp", 2);
    t.set_step(P0, Step::PrecombatMain);
    t.answer_yes(P0, true);
    t.advance_to(P0, Step::End);
    t.settle();
    t.g.resolve_top();
    t.answer_targets(P0, targets);
    t.settle();
}

#[test]
fn mohiams_two_targets_are_both_needed_and_affected_while_legal() {
    cr!("608.2b", "603.3d", "115.1");
    // P1 is an illegal target when the ability resolves.
    let mut t = TestGame::new(3);
    let c = [P1, P2].map(|p| t.library_top(p, "Hill Giant"));
    mohiam(&mut t, &[P1.into(), P2.into()]);
    assert_eq!(t.stack_len(), 1);
    t.battlefield(P1, "Leyline of Sanctity");
    t.g.recompute();
    t.resolve_all();
    assert_eq!(c.map(|x| t.zone(x)), [Zone::Library(P1), Zone::Exile]);
    assert_eq!([P0, P1, P2].map(|p| t.life(p)), [20, 20, 16]);
    // Two players, one of whom can't be targeted: the ability is removed from the stack.
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Leyline of Sanctity");
    let c = [P0, P1].map(|p| t.library_top(p, "Hill Giant"));
    mohiam(&mut t, &[P0.into(), P1.into()]);
    assert_eq!(t.stack_len(), 0);
    assert_eq!(c.map(|x| t.zone(x)), [Zone::Library(P0), Zone::Library(P1)]);
    // You're a player like another.
    let mut t = TestGame::new(2);
    let c = [P0, P1].map(|p| t.library_top(p, "Hill Giant"));
    mohiam(&mut t, &[P0.into(), P1.into()]);
    t.resolve_all();
    assert_eq!(c.map(|x| t.zone(x)), [Zone::Exile; 2]);
    assert_eq!([P0, P1].map(|p| t.life(p)), [16, 16]);
}

// --- Daniels, Temporal Agent ----------------------------------------------------------

#[test]
fn daniels_is_its_owners_card_in_the_graveyard() {
    cr!("400.3", "602.2");
    let mut t = TestGame::new(3);
    let daniels = t.battlefield(P0, "Daniels, Temporal Agent");
    steal(&mut t, daniels, P1);
    casts(&mut t, P2, "Murder", Some(daniels.into()));
    t.resolve_all();
    assert_eq!(t.zone(daniels), Zone::Graveyard(P0));
    let daniels = t.g.current(daniels);
    t.lands(P0, "Swamp", 2);
    t.lands(P1, "Swamp", 2);
    assert!(!activate(&mut t, P1, daniels, &[]));
    assert!(activate(&mut t, P0, daniels, &[]));
    t.resolve_all();
    assert_eq!([P0, P1].map(|p| t.life(p)), [22, 20]);
}

// --- Unification ----------------------------------------------------------------------

#[test]
fn unification_draws_the_cards_before_the_creature_is_shuffled_in() {
    cr!("608.2c", "121.4", "704.5b");
    // With one card in the library, the second draw finds none: the creature is still on the
    // battlefield.
    let mut t = TestGame::new(3);
    let bears = t.battlefield(P1, "Grizzly Bears");
    cut_library(&mut t, P1, 1);
    t.answer_targets(P0, &[bears.into()]);
    t.enter(P0, "Unification");
    t.resolve_all();
    assert_eq!([P0, P1, P2].map(|p| t.has_lost(p)), [false, true, false]);
}

#[test]
fn unification_shuffles_the_library_of_a_tokens_owner() {
    cr!("111.2", "701.24c", "704.5d");
    let mut t = TestGame::new(3);
    casts(&mut t, P1, "Raise the Alarm", None);
    t.resolve_all();
    let token = t.g.permanents().find(|o| o.is_token()).unwrap().id;
    steal(&mut t, token, P2);
    let size = t.library_size(P1);
    let shuffled = shuffles(&t, P1);
    t.answer_targets(P0, &[token.into()]);
    t.enter(P0, "Unification");
    t.resolve_all();
    assert_eq!([P0, P1, P2].map(|p| t.hand_size(p)), [0, 2, 0]);
    assert!(!t.on_battlefield(token));
    assert_eq!(t.library_size(P1), size - 2);
    assert_eq!(shuffles(&t, P1), shuffled + 1);
}

#[test]
fn unification_chapter_three_needs_its_target_and_the_saga_goes() {
    cr!("608.2b", "715.4");
    let mut t = TestGame::new(3);
    let saga = t.battlefield(P0, "Unification");
    t.answer_targets(P0, &[P1.into()]);
    t.g.add_counters(Entity::Object(saga), "lore", 3, None);
    t.settle();
    t.battlefield(P1, "Leyline of Sanctity");
    t.g.recompute();
    let hands = [P0, P1, P2].map(|p| t.hand_size(p));
    t.resolve_all();
    assert_eq!([P0, P1, P2].map(|p| t.hand_size(p)), hands, "no one draws");
    assert_eq!(t.zone(saga), Zone::Graveyard(P0));
}

#[test]
fn unification_chapter_two_is_optional_and_takes_spacecraft_only() {
    cr!("608.2d", "110.4a");
    for yes in [true, false] {
        let mut t = TestGame::new(2);
        let frigate = t.graveyard(P0, "Lumen-Class Frigate");
        let ring = t.hand(P0, "Sol Ring");
        let theirs = t.graveyard(P1, "Lumen-Class Frigate");
        let saga = t.battlefield(P0, "Unification");
        t.g.add_counters(Entity::Object(saga), "lore", 1, None);
        t.settle();
        t.clear_answers();
        t.answer_targets(P0, &[]);
        t.resolve_all();
        t.g.add_counters(Entity::Object(saga), "lore", 1, None);
        t.answer_yes(P0, yes);
        t.answer_choose(P0, &if yes { vec![frigate.into()] } else { vec![] });
        t.resolve_all();
        assert_eq!(t.on_battlefield(frigate), yes);
        assert_eq!(t.zone(ring), Zone::Hand(P0));
        assert_eq!(t.zone(theirs), Zone::Graveyard(P1));
        for (_, d) in t.offered() {
            if let Decision::ChooseEntities { candidates, .. } = d {
                assert!(!candidates.contains(&ring.into()));
                assert!(!candidates.contains(&theirs.into()));
            }
        }
    }
}

// --- Case of the Lost Witness ---------------------------------------------------------

#[test]
fn a_stolen_case_of_the_lost_witness_shows_the_thiefs_library() {
    cr!("113.8", "720.3c", "601.3");
    let mut t = TestGame::new(3);
    let case = t.battlefield(P0, "Case of the Lost Witness");
    t.battlefield(P0, "Fblthp, the Lost");
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert!(cases::is_solved(&t.g, case));
    steal(&mut t, case, P1);
    assert!(cases::is_solved(&t.g, case));
    let [mine, theirs] = [P0, P1].map(|p| t.library_top(p, "Lightning Bolt"));
    let sees = |t: &TestGame, c| [P0, P1].map(|p| can_see_in_library(&t.g, p, c));
    assert_eq!(sees(&t, mine), [false, false]);
    assert_eq!(sees(&t, theirs), [false, true]);
    rich(&mut t, P0);
    rich(&mut t, P1);
    assert!(t.cast(P0, mine).target(P2).try_go().is_err());
    t.clear_answers();
    t.cast(P1, theirs).target(P2).go();
    t.resolve_all();
    assert_eq!(t.life(P2), 17);
}

// --- Q, Stacking the Deck -------------------------------------------------------------

#[test]
fn q_copies_the_card_even_after_it_has_left_exile() {
    cr!("113.7a", "608.2h", "707.12");
    // With the ability on the stack, the card is shuffled into its owner's library, or put
    // into their graveyard: "this card" is copied as it last existed, in exile.
    for card in ["Riftsweeper", "Pull from Eternity"] {
        let mut t = TestGame::new(2);
        let bolt = q_exiles(&mut t, "Lightning Bolt");
        rich(&mut t, P0);
        t.hand(P0, "Grizzly Bears");
        assert!(activate(&mut t, P0, bolt, &[]));
        if card == "Riftsweeper" {
            t.answer_targets(P1, &[bolt.into()]);
            t.enter(P1, card);
        } else {
            casts(&mut t, P1, card, Some(bolt.into()));
        }
        t.settle();
        resolve_one(&mut t);
        assert_ne!(t.zone(bolt), Zone::Exile, "{card}");
        t.answer_yes(P0, true);
        t.answer_targets(P0, &[P1.into()]);
        t.resolve();
        assert_eq!(t.stack_len(), 1, "{card}: the copy is cast");
        t.resolve_all();
        assert_eq!(t.life(P1), 17, "{card}");
        // The card itself no longer has the ability.
        let abilities = &t.obj_now(bolt).chars.abilities;
        let activated = |a: &Ability| matches!(a.kind, AbilityKind::Activated(_));
        assert!(!abilities.iter().any(activated), "{card}");
    }
}

#[test]
fn q_casts_the_copy_as_either_face_or_as_an_adventure() {
    cr!("707.12", "712.8b", "716.3");
    let cast = |name: &str, face: usize, at: &[Entity]| {
        let mut t = TestGame::new(2);
        let c = q_exiles(&mut t, name);
        rich(&mut t, P0);
        t.hand(P0, "Grizzly Bears");
        // The ability Q gave it is its last one.
        let is_activated = |a: &&Ability| matches!(a.kind, AbilityKind::Activated(_));
        let n = t
            .obj_now(c)
            .chars
            .abilities
            .iter()
            .filter(is_activated)
            .count();
        t.activate(P0, c, n - 1, &[]).unwrap();
        t.answer_yes(P0, true);
        t.answer(P0, DecisionKind::Option, Answer::Index(face));
        t.answer_targets(P0, at);
        t.resolve_all();
        assert_eq!(t.zone(c), Zone::Exile, "the card stays");
        t
    };
    // Esika, God of the Tree // The Prismatic Bridge.
    for (face, name) in [(0, "Esika, God of the Tree"), (1, "The Prismatic Bridge")] {
        let t = cast("Esika, God of the Tree // The Prismatic Bridge", face, &[]);
        let tokens: Vec<_> =
            t.g.permanents()
                .filter(|o| o.is_token())
                .map(|o| o.chars.name.clone())
                .collect();
        assert_eq!(tokens, [name]);
    }
    // Bonecrusher Giant // Stomp (2 damage to any target).
    let t = cast("Bonecrusher Giant // Stomp", 1, &[P1.into()]);
    assert_eq!(t.life(P1), 18);
    assert!(!t.g.permanents().any(|o| o.is_token()));
}

// --- Cmdr. Troi, Outgoing Empath ------------------------------------------------------

#[test]
fn trois_copy_of_a_permanent_spell_is_a_token_you_control() {
    cr!("707.10f", "608.3f");
    ruling!(
        "Cmdr. Troi, Outgoing Empath",
        "A resolving copy of a permanent spell becomes a token. That token isn't \"created\" and won't interact with abilities that care about tokens being created."
    );
    let mut t = TestGame::new(3);
    // "If one or more tokens would be created under your control, twice that many ..."
    t.battlefield(P0, "Parallel Lives");
    let giant = t.hand(P1, "Hill Giant");
    troi(&mut t, Some(giant), &[], &[]);
    assert_eq!(t.stack_len(), 2);
    t.resolve_all();
    let all = t.named_on_battlefield("Hill Giant");
    assert_eq!(all.len(), 2);
    assert_eq!(t.obj_now(giant).controller, P1);
    let token = all.into_iter().find(|o| t.g.obj(*o).is_token()).unwrap();
    assert_eq!(t.obj_now(token).controller, P0);
    assert_eq!(t.obj_now(token).owner, P0);
}

// --- Brazen Bluff ---------------------------------------------------------------------

#[test]
fn brazen_bluff_asks_the_spells_controller_who_may_not_own_it() {
    cr!("608.2c", "112.2");
    // P1 casts P2's Lightning Bolt with Kuroki.
    let mut t = TestGame::new(3);
    let bolt = t.hand(P2, "Lightning Bolt");
    t.battlefield(P1, "Kuroki, Thief of Talents");
    t.set_step(P1, Step::PostcombatMain);
    t.advance_to(P1, Step::End);
    t.answer_targets(P1, &[P2.into()]);
    t.answer_yes(P2, true);
    t.answer_choose(P1, &[bolt.into()]);
    t.answer_targets(P1, &[P0.into()]);
    resolve_one(&mut t);
    assert_eq!(t.zone(bolt), Zone::Stack);
    assert_eq!(t.obj_now(bolt).controller, P1);
    let spell = t.g.current(bolt);
    casts(&mut t, P0, "Brazen Bluff", Some(spell.into()));
    let before = [P1, P2].map(|p| asked(&t, p, |d| matches!(d, Decision::YesNo { .. })));
    t.answer_yes(P1, true);
    t.answer_yes(P2, false);
    t.resolve();
    let after = [P1, P2].map(|p| asked(&t, p, |d| matches!(d, Decision::YesNo { .. })));
    assert_eq!([after[0] - before[0], after[1] - before[1]], [1, 0]);
    assert_eq!(t.zone(bolt), Zone::Exile);
}

// --- Alexander, Ship's Fool -----------------------------------------------------------

#[test]
fn alexander_when_a_player_has_no_card_or_cant_draw() {
    cr!("701.20a", "202.3d", "704.5b", "609.3");
    // P1 has no card to reveal; P2's Fire // Ice ({1}{R} and {1}{U}) has mana value 4.
    let mut t = TestGame::new(3);
    let alex = t.battlefield(P0, "Alexander, Ship's Fool");
    t.library_top(P0, "Forest");
    cut_library(&mut t, P1, 0);
    let split = t.library_top(P2, "Fire // Ice");
    assert!(activate(&mut t, P0, alex, &[]));
    t.g.resolve_top();
    assert_eq!(40 - t.life(P1) - t.life(P2), 4);
    assert_eq!(t.zone(split), Zone::Hand(P2));
    t.g.settle();
    assert!(t.has_lost(P1));
    // A player who can't draw still reveals.
    let mut t = TestGame::new(2);
    let alex = t.battlefield(P0, "Alexander, Ship's Fool");
    t.battlefield(P1, "Omen Machine");
    t.library_top(P0, "Forest");
    let giant = t.library_top(P1, "Hill Giant");
    assert!(activate(&mut t, P0, alex, &[]));
    t.resolve_all();
    assert_eq!(t.life(P1), 16);
    assert_eq!(t.zone(giant), Zone::Library(P1));
}

#[test]
fn alexander_counts_the_cards_revealed_not_the_cards_drawn() {
    cr!("608.2c", "614.6", "701.20b");
    ruling!(
        "Alexander, Ship's Fool",
        "Except in some very unusual cases, the card each player reveals is the one they'll draw."
    );
    // P1's Notion Thief draws the others' cards for them: P1's own top card, and two more
    // that nobody revealed.
    let mut t = TestGame::new(3);
    let alex = t.battlefield(P0, "Alexander, Ship's Fool");
    t.battlefield(P1, "Notion Thief");
    t.library_top(P0, "Forest");
    let revealed = t.library_top(P2, "Grizzly Bears");
    let unseen = t.library_top(P1, "Colossal Dreadmaw");
    t.library_top(P1, "Shock");
    assert!(activate(&mut t, P0, alex, &[]));
    t.resolve_all();
    assert_eq!(t.zone(revealed), Zone::Library(P2));
    assert_eq!(t.zone(unseen), Zone::Hand(P1));
    assert_eq!(40 - t.life(P1) - t.life(P2), 2, "{}", t.dump_log());
    // With Thought Reflection P0 draws two cards for one.
    let mut t = TestGame::new(2);
    let alex = t.battlefield(P0, "Alexander, Ship's Fool");
    t.battlefield(P0, "Thought Reflection");
    let second = t.library_top(P0, "Colossal Dreadmaw");
    t.library_top(P0, "Grizzly Bears");
    t.library_top(P1, "Forest");
    assert!(activate(&mut t, P0, alex, &[]));
    t.resolve_all();
    assert_eq!(t.zone(second), Zone::Hand(P0));
    assert_eq!(t.life(P1), 18);
}

// --- Starfleet Communicator -----------------------------------------------------------

#[test]
fn the_communicators_copy_resolves_though_the_original_is_countered() {
    cr!("707.10", "701.6a", "113.7a");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let spell = casts(&mut t, P0, "Starfleet Communicator", None);
    t.settle();
    casts(&mut t, P1, "Counterspell", Some(spell.into()));
    t.resolve();
    assert_eq!(t.zone(spell), Zone::Graveyard(P0));
    t.resolve_all();
    let all = t.named_on_battlefield("Starfleet Communicator");
    assert_eq!(all.len(), 1);
    assert!(t.g.obj(all[0]).is_token());
}

#[test]
fn the_communicators_ability_is_the_equipped_creatures_controllers() {
    cr!("113.8", "301.5d", "603.3a");
    // P1 controls two creatures P0's Communicators are attached to.
    let mut t = TestGame::new(3);
    let c = [P1, P1, P0].map(|p| t.battlefield(p, "Hill Giant"));
    for x in c {
        let e = t.battlefield(P0, "Starfleet Communicator");
        t.g.attach(e, Entity::Object(x));
    }
    t.g.recompute();
    let forest = t.hand(P1, "Forest");
    t.set_step(P1, Step::BeginningOfCombat);
    let hands = [P0, P1].map(|p| t.hand_size(p));
    declare(&mut t, &[(c[0], P0.into())]);
    t.advance_to_step(Step::DeclareAttackers);
    t.answer_yes(P1, true);
    t.answer_choose(P1, &[forest.into()]);
    t.resolve_all();
    // P1's other creature with one: X is 1. The Forest is put onto the battlefield.
    assert_eq!([P0, P1].map(|p| t.hand_size(p)), hands);
    assert!(t.on_battlefield(forest) && t.obj_now(forest).tapped);
    assert_eq!(t.obj_now(forest).controller, P1);
}

// --- Niv-Mizzet, Ghost Counsel --------------------------------------------------------

#[test]
fn niv_mizzets_that_much_is_the_life_you_really_gained() {
    cr!("614.1a", "119.10", "707.10", "118.12");
    // "If you would gain life, you gain twice that much life instead."
    let mut t = TestGame::new(2);
    let niv = t.battlefield(P0, "Niv-Mizzet, Ghost Counsel");
    t.battlefield(P0, "Rhox Faithmender");
    t.answer_yes(P0, true);
    t.activate(P0, niv, 0, &[]).unwrap();
    t.resolve_all();
    assert_eq!((t.life(P0), t.hand_size(P0)), (20, 2));
    // Its copied trigger: that much again, paid for separately.
    let mut t = TestGame::new(2);
    let niv = t.battlefield(P0, "Niv-Mizzet, Ghost Counsel");
    let resonator = t.battlefield(P0, "Strionic Resonator");
    t.lands(P0, "Island", 2);
    t.activate(P0, niv, 0, &[]).unwrap();
    resolve_one(&mut t);
    let trigger = *t.g.stack.last().unwrap();
    assert!(activate(&mut t, P0, resonator, &[trigger.into()]));
    t.resolve();
    t.answer_yes(P0, true);
    t.answer_yes(P0, true);
    t.resolve_all();
    assert_eq!((t.life(P0), t.hand_size(P0)), (19, 2));
    // No draw is possible: the life can be paid all the same.
    let mut t = TestGame::new(2);
    let niv = t.battlefield(P0, "Niv-Mizzet, Ghost Counsel");
    t.battlefield(P1, "Omen Machine");
    t.answer_yes(P0, true);
    t.activate(P0, niv, 0, &[]).unwrap();
    t.resolve_all();
    assert_eq!((t.life(P0), t.hand_size(P0)), (20, 0));
}

// --- Shai-Hulud -----------------------------------------------------------------------

#[test]
fn shai_huluds_player_may_find_fewer_cards_among_those_they_see() {
    cr!("701.23b", "701.24a", "614.1a");
    interp!("for-each-player-who-lost-something-one-search");
    // "If an opponent would search a library, that player searches the top four cards of
    // that library instead."
    for (censor, choose_all) in [(true, true), (false, true), (false, false)] {
        let mut t = TestGame::new(3);
        if censor {
            t.battlefield(P1, "Aven Mindcensor");
        }
        t.battlefield(P1, "Sol Ring");
        t.battlefield(P2, "Sol Ring");
        let deep = t.library_top(P0, "Forest");
        for _ in 0..3 {
            t.library_top(P0, "Hill Giant");
        }
        let top = t.library_top(P0, "Forest");
        let chosen: &[Entity] = if choose_all {
            &[deep.into(), top.into()]
        } else {
            &[top.into()]
        };
        t.answer_choose_moved(P0, chosen);
        t.enter(P0, "Shai-Hulud");
        t.settle();
        let shuffled = shuffles(&t, P0);
        t.resolve_all();
        assert_eq!(shuffles(&t, P0), shuffled + 1);
        assert!(t.on_battlefield(top));
        assert_eq!(t.on_battlefield(deep), !censor && choose_all);
    }
}

#[test]
fn shai_hulud_counts_players_who_controlled_what_was_really_destroyed() {
    cr!("701.8a", "701.19a", "608.2h", "707.10");
    let mut t = TestGame::new(4);
    // P1's only artifacts are Treasure tokens; P2's ring is regenerated.
    t.set_step(P1, Step::PrecombatMain);
    casts(&mut t, P1, "Strike It Rich", None);
    t.resolve_all();
    let jar = t.battlefield(P2, "Welding Jar");
    let ring = t.battlefield(P2, "Sol Ring");
    t.battlefield(P3, "Grizzly Bears");
    for _ in 0..4 {
        t.library_top(P0, "Forest");
    }
    // Panharmonicon, P0's own artifact: the ability triggers twice.
    t.battlefield(P0, "Panharmonicon");
    t.enter(P0, "Shai-Hulud");
    t.settle();
    assert_eq!(t.stack_len(), 2);
    assert!(activate(&mut t, P2, jar, &[ring.into()]));
    t.resolve(); // the Jar's ability
    resolve_one(&mut t);
    assert!(t.on_battlefield(ring), "regenerated");
    let found = |t: &TestGame| {
        let all = t.named_on_battlefield("Forest");
        all.iter()
            .filter(|o| t.obj_now(**o).controller == P0)
            .count()
    };
    assert_eq!(found(&t), 2, "for P0 and P1");
    // The second one destroys P2's ring, and nothing of anyone else's.
    resolve_one(&mut t);
    assert!(!t.on_battlefield(ring));
    assert_eq!(found(&t), 3);
}

// --- The Holodeck ---------------------------------------------------------------------

#[test]
fn each_holodeck_plays_one_card_and_one_that_returns_is_a_new_one() {
    cr!("400.7", "601.3", "701.6a");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Mirror Gallery");
    let decks = [
        t.battlefield(P0, "The Holodeck"),
        t.battlefield(P0, "The Holodeck"),
    ];
    rich(&mut t, P0);
    t.set_step(P0, Step::PrecombatMain);
    let c: Vec<ObjectId> = (0..4)
        .map(|_| outside(&mut t, P0, "Savannah Lions"))
        .collect();
    let can = |t: &mut TestGame, c: ObjectId| {
        let ok = t.cast(P0, c).try_go().is_ok();
        t.clear_answers();
        ok
    };
    // A countered spell was played all the same.
    assert!(can(&mut t, c[0]));
    let spell = *t.g.stack.last().unwrap();
    casts(&mut t, P1, "Counterspell", Some(spell.into()));
    t.resolve_all();
    assert_eq!(t.zone(c[0]), Zone::Graveyard(P0));
    assert!(can(&mut t, c[1]), "the other Holodeck");
    t.resolve_all();
    assert!(!can(&mut t, c[2]), "each once");
    let exiled =
        t.g.move_object(decks[0], Zone::Exile, MoveCause::Effect, None)
            .unwrap();
    t.g.move_object(exiled, Zone::Battlefield, MoveCause::Effect, None);
    t.settle();
    assert!(can(&mut t, c[2]));
    t.resolve_all();
    assert!(!can(&mut t, c[3]));
}
