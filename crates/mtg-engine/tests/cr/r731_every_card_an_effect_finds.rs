//! CR 713.8c, 731.3c: an effect that finds the new object a melded or merged permanent
//! becomes finds each of its cards, and does to each what it does to "that card".

use mtg_engine::keywords::KeywordKind;
use mtg_engine::kwa::bending::AIRBEND_METHOD;
use mtg_engine::mana::ManaType;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::counters;
use mtg_engine::*;

/// Hanweir, the Writhing Township (7/4), melded from Hanweir Garrison, a creature card, and
/// Hanweir Battlements, a land card.
fn township(t: &mut TestGame, p: PlayerId) -> ObjectId {
    let garrison = t.exile(p, "Hanweir Garrison");
    let battlements = t.exile(p, "Hanweir Battlements");
    let whole = card("Hanweir, the Writhing Township");
    let id = merge::meld(&mut t.g, garrison, battlements, whole, p).expect("meld");
    t.g.recompute();
    id
}

/// Gemrazer (4/4) mutated over Grizzly Bears.
fn gemrazer_over_bears(t: &mut TestGame, p: PlayerId) -> ObjectId {
    let bears = t.battlefield(p, "Grizzly Bears");
    gemrazer_over(t, p, bears)
}

/// `p` casts Gemrazer (4/4) for its mutate cost, over their `creature`.
fn gemrazer_over(t: &mut TestGame, p: PlayerId, creature: ObjectId) -> ObjectId {
    // (A creature spell: in its controller's main phase.)
    let active = t.g.turn.active;
    t.set_step(p, Step::PrecombatMain);
    let gem = t.hand(p, "Gemrazer");
    let pool = &mut t.g.players[p.idx()].mana_pool;
    pool.add_type(ManaType::G, 3);
    t.g.turn.priority = Some(p);
    t.cast(p, gem)
        .method(CastMethod::Keyword(KeywordKind::Mutate))
        .target(creature)
        .go();
    t.answer(p, DecisionKind::Option, Answer::Index(0));
    t.resolve_all();
    assert_eq!(t.g.obj(creature).chars.name, "Gemrazer");
    t.set_step(active, Step::PrecombatMain);
    creature
}

/// How each is made, with the names of its cards.
const MADE: [(fn(&mut TestGame, PlayerId) -> ObjectId, [&str; 2]); 2] = [
    (township, ["Hanweir Garrison", "Hanweir Battlements"]),
    (gemrazer_over_bears, ["Gemrazer", "Grizzly Bears"]),
];

fn count(t: &TestGame, zone: Zone, name: &str) -> usize {
    t.g.find_in_zone(zone, name).len()
}

#[test]
fn both_cards_of_a_sacrificed_melded_creature_return_with_counters() {
    cr!("713.8c", "122.6");
    // Heart-Shaped Herb: "{2}, {T}, Sacrifice this artifact: You may sacrifice a creature. If
    // you do, return that card to the battlefield under its owner's control with three +1/+1
    // counters on it and you become the monarch."
    let mut t = TestGame::new(2);
    let whole = township(&mut t, P0);
    let herb = t.battlefield(P0, "Heart-Shaped Herb");
    t.lands(P0, "Island", 2);
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[whole.into()]);
    t.activate(P0, herb, 0, &[]).unwrap();
    t.resolve_all();
    for name in ["Hanweir Garrison", "Hanweir Battlements"] {
        let back = t.named_on_battlefield(name);
        assert_eq!(back.len(), 1, "{name}");
        assert_eq!(t.counters(back[0], counters::PLUS1), 3, "{name}");
    }
    assert_eq!(t.g.monarch, Some(P0));
}

#[test]
fn only_the_creature_card_of_a_melded_creature_put_into_a_graveyard_returns() {
    cr!("713.8c");
    // Come Back Wrong: "Destroy target creature. If a creature card is put into a graveyard
    // this way, return it to the battlefield under your control."
    // Whichever of the two cards their owner puts into the graveyard first.
    for first in [0, 1] {
        let mut t = TestGame::new(2);
        let whole = township(&mut t, P1);
        t.lands(P0, "Swamp", 3);
        let spell = t.hand(P0, "Come Back Wrong");
        t.answer(
            P1,
            DecisionKind::Order,
            Answer::Indices(vec![first, 1 - first]),
        );
        t.cast(P0, spell).target(whole).go();
        t.resolve_all();
        let garrison = t.named_on_battlefield("Hanweir Garrison");
        assert_eq!(garrison.len(), 1);
        assert_eq!(t.g.obj(garrison[0]).controller, P0);
        assert!(t.named_on_battlefield("Hanweir Battlements").is_empty());
        assert_eq!(count(&t, Zone::Graveyard(P1), "Hanweir Battlements"), 1);
    }
}

#[test]
fn every_card_exiled_for_a_copy_comes_back_with_it() {
    cr!("713.8c", "731.3c");
    ruling!(
        "Hofri Ghostforge",
        "When it leaves the battlefield, you return only that card to your graveyard, not any other card exiled by Hofri."
    );
    // Hofri Ghostforge: "Whenever another nontoken creature you control dies, exile it. If you
    // do, create a token that's a copy of that creature, except it's a Spirit in addition to
    // its other types and it has "When this token leaves the battlefield, return the exiled
    // card to its owner's graveyard.""
    for (make, cards) in MADE {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Hofri Ghostforge");
        let giant = t.battlefield(P0, "Hill Giant");
        t.g.destroy(giant, None);
        t.resolve_all();
        let creature = make(&mut t, P0);
        let name = t.g.obj(creature).chars.name.clone();
        t.g.destroy(creature, None);
        t.resolve_all();
        for c in cards {
            assert_eq!(count(&t, Zone::Exile, c), 1, "{c}");
        }
        let token = t.named_on_battlefield(&name);
        assert_eq!(token.len(), 1, "{name}");
        t.g.destroy(token[0], None);
        t.resolve_all();
        for c in cards {
            assert_eq!(count(&t, Zone::Graveyard(P0), c), 1, "{c}");
        }
        assert_eq!(count(&t, Zone::Exile, "Hill Giant"), 1);
    }
}

#[test]
fn every_card_exiled_until_a_permanent_leaves_comes_back() {
    cr!("610.3", "610.3c", "713.8c", "731.3c");
    // Banishing Light: "When this enchantment enters, exile target nonland permanent an
    // opponent controls until this enchantment leaves the battlefield."
    for (make, cards) in MADE {
        let mut t = TestGame::new(2);
        let permanent = make(&mut t, P1);
        t.answer_targets(P0, &[permanent.into()]);
        let light = t.enter(P0, "Banishing Light");
        t.resolve_all();
        for c in cards {
            assert_eq!(count(&t, Zone::Exile, c), 1, "{c}");
        }
        t.g.destroy(light, None);
        t.settle();
        for c in cards {
            let back = t.named_on_battlefield(c);
            assert_eq!(back.len(), 1, "{c}");
            assert_eq!(t.g.obj(back[0]).controller, P1, "{c}");
        }
    }
}

#[test]
fn every_card_of_a_permanent_that_died_was_put_into_the_graveyard_from_the_battlefield() {
    cr!("713.8", "731.3");
    // Faith's Reward: "Return to the battlefield all permanent cards in your graveyard that
    // were put there from the battlefield this turn."
    for (make, cards) in MADE {
        let mut t = TestGame::new(2);
        let permanent = make(&mut t, P0);
        t.graveyard(P0, "Hill Giant");
        t.g.destroy(permanent, None);
        t.lands(P0, "Plains", 4);
        let reward = t.hand(P0, "Faith's Reward");
        t.cast(P0, reward).go();
        t.resolve_all();
        for c in cards {
            assert_eq!(t.named_on_battlefield(c).len(), 1, "{c}");
        }
        assert_eq!(count(&t, Zone::Graveyard(P0), "Hill Giant"), 1);
    }
}

#[test]
fn a_melded_or_merged_creature_is_one_creature_that_moved_and_several_cards() {
    cr!("713.8e", "731.2d", "731.3");
    ruling!(
        "Paradoxical Outcome",
        "If a melded or merged permanent is returned to your hand this way, you'll draw a card for each of its components that are cards."
    );
    let cast = |t: &mut TestGame, name: &str, x: i64, target: Option<ObjectId>| {
        for land in ["Plains", "Island"] {
            t.lands(P0, land, 5);
        }
        let spell = t.hand(P0, name);
        let mut spell = t.cast(P0, spell).x(x);
        if let Some(target) = target {
            spell = spell.target(target);
        }
        spell.go();
        t.resolve_all();
    };
    for (make, _) in MADE {
        // Fumigate: "Destroy all creatures. You gain 1 life for each creature destroyed this
        // way."
        let mut t = TestGame::new(2);
        make(&mut t, P1);
        t.battlefield(P1, "Hill Giant");
        cast(&mut t, "Fumigate", 0, None);
        assert_eq!(t.life(P0), 22);
        // Curse of the Swine: "Exile X target creatures. For each creature exiled this way, its
        // controller creates a 2/2 green Boar creature token."
        let mut t = TestGame::new(2);
        let creature = make(&mut t, P1);
        cast(&mut t, "Curse of the Swine", 1, Some(creature));
        assert_eq!(t.named_on_battlefield("Boar Token").len(), 1);
        // Paradoxical Outcome: "Return any number of target nonland, nontoken permanents you
        // control to their owners' hands. Draw a card for each card returned to your hand this
        // way."
        let mut t = TestGame::new(2);
        let creature = make(&mut t, P0);
        let before = t.hand_size(P0);
        cast(&mut t, "Paradoxical Outcome", 0, Some(creature));
        assert_eq!(t.hand_size(P0), before + 2 + 2);
    }
    // Gemrazer over a token (a nontoken permanent, CR 731.2d): one card is returned.
    let mut t = TestGame::new(2);
    t.lands(P0, "Forest", 5);
    let call = t.hand(P0, "Call of the Herd");
    t.cast(P0, call).go();
    t.resolve_all();
    let elephant = t.named_on_battlefield("Elephant Token")[0];
    gemrazer_over(&mut t, P0, elephant);
    let before = t.hand_size(P0);
    cast(&mut t, "Paradoxical Outcome", 0, Some(elephant));
    assert_eq!(t.hand_size(P0), before + 1 + 1);
}

#[test]
fn each_card_of_an_exiled_merged_creature_has_the_counter_put_on_it() {
    cr!("731.3c", "104.3e");
    // Etrata, the Silencer: "... exile target creature that player controls and put a hit
    // counter on that card. That player loses the game if they own three or more exiled cards
    // with hit counters on them."
    let attacked = |earlier: bool| {
        let mut t = TestGame::new(3);
        let etrata = t.battlefield(P0, "Etrata, the Silencer");
        if earlier {
            let earlier = t.exile(P1, "Craw Wurm");
            t.g.add_counters(earlier.into(), "hit", 1, None);
        }
        let creature = gemrazer_over_bears(&mut t, P1);
        t.answer_targets(P0, &[creature.into()]);
        t.attack(&[(etrata, P1.into())], &[]);
        t.resolve_all();
        t
    };
    let t = attacked(false);
    for c in ["Gemrazer", "Grizzly Bears"] {
        let exiled = t.g.find_in_zone(Zone::Exile, c);
        assert_eq!(exiled.len(), 1, "{c}");
        assert_eq!(t.counters(exiled[0], "hit"), 1, "{c}");
    }
    assert!(!t.has_lost(P1));
    // With one more, they're three.
    assert!(attacked(true).has_lost(P1));
}

#[test]
fn a_merged_creature_returned_later_returns_as_each_of_its_cards() {
    cr!("731.3c");
    ruling!(
        "Vanish into Memory",
        "Vanish into Memory cares about the creature's power just before it left the battlefield"
    );
    // "Exile target creature. You draw cards equal to that creature's power. At the beginning
    // of your next upkeep, return that card to the battlefield under its owner's control. If
    // you do, discard cards equal to that creature's toughness."
    let mut t = TestGame::new(2);
    let creature = gemrazer_over_bears(&mut t, P1);
    t.lands(P0, "Plains", 2);
    t.lands(P0, "Island", 2);
    let vanish = t.hand(P0, "Vanish into Memory");
    t.cast(P0, vanish).target(creature).go();
    let before = t.hand_size(P0);
    t.resolve_all();
    assert_eq!(t.hand_size(P0), before + 4);
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::Upkeep);
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Gemrazer").len(), 1);
    assert_eq!(t.named_on_battlefield("Grizzly Bears").len(), 1);
}

#[test]
fn each_card_of_an_airbent_merged_creature_can_be_cast() {
    cr!("701.65a", "731.3c");
    ruling!(
        "Airbending Lesson",
        "For each card exiled this way, for as long as it's exiled, its owner may cast it from exile by paying {2} rather than paying its mana cost."
    );
    let mut t = TestGame::new(2);
    let creature = gemrazer_over_bears(&mut t, P0);
    t.lands(P0, "Plains", 7);
    let lesson = t.hand(P0, "Airbending Lesson");
    t.cast(P0, lesson).target(creature).go();
    t.resolve_all();
    for c in ["Gemrazer", "Grizzly Bears"] {
        let exiled = t.g.find_in_zone(Zone::Exile, c);
        assert_eq!(exiled.len(), 1, "{c}");
        t.cast(P0, exiled[0])
            .method(CastMethod::Alternative(AIRBEND_METHOD))
            .go();
        t.resolve_all();
        assert_eq!(t.named_on_battlefield(c).len(), 1, "{c}");
    }
}

#[test]
fn a_prototyped_cards_characteristics_are_its_own_component() {
    cr!("731.2a", "702.140e", "719.3b");
    // Blitz Automaton ({7} 6/4) cast prototyped is a red 3/2 with mana cost {2}{R}.
    for automaton_on_top in [true, false] {
        let mut t = TestGame::new(2);
        t.lands(P0, "Mountain", 3);
        let card = t.hand(P0, "Blitz Automaton");
        t.cast(P0, card)
            .method(CastMethod::Keyword(KeywordKind::Prototype))
            .go();
        t.resolve_all();
        let automaton = t.named_on_battlefield("Blitz Automaton")[0];
        assert_eq!(t.pt(automaton), (3, 2));
        let gem = t.hand(P0, "Gemrazer");
        let pool = &mut t.g.players[0].mana_pool;
        pool.add_type(ManaType::G, 3);
        t.cast(P0, gem)
            .method(CastMethod::Keyword(KeywordKind::Mutate))
            .target(automaton)
            .go();
        let answer = Answer::Index(usize::from(automaton_on_top));
        t.answer(P0, DecisionKind::Option, answer);
        t.resolve_all();
        let expected = if automaton_on_top { (3, 2) } else { (4, 4) };
        assert_eq!(t.pt(automaton), expected);
        assert!(t.g.obj(automaton).has_keyword(KeywordKind::Haste));
        assert!(t.g.obj(automaton).has_keyword(KeywordKind::Reach));
    }
}

#[test]
fn a_look_back_trigger_knows_what_its_equipment_was_attached_to() {
    cr!("603.10a", "704.3");
    ruling!(
        "Scythe of the Wretched",
        "Scythe of the Wretched needs to equip your creature when the other creature goes to the graveyard for the ability to trigger"
    );
    // "Whenever a creature dealt damage by equipped creature this turn dies, return that card
    // to the battlefield under your control. Attach this Equipment to that creature."
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let scythe = t.battlefield(P0, "Scythe of the Wretched");
    t.g.attach(scythe, bears.into());
    t.g.recompute();
    let giant = t.battlefield(P1, "Craw Wurm");
    t.g.objects[giant.0 as usize].damage = 0;
    // The 4/4 Bears and the 6/4 Wurm deal each other lethal damage: both die at once.
    t.attack(&[(bears, P1.into())], &[(giant, bears)]);
    t.resolve_all();
    assert!(t.in_graveyard(P0, "Grizzly Bears"));
    let wurm = t.named_on_battlefield("Craw Wurm");
    assert_eq!(wurm.len(), 1, "{}", t.dump_log());
    assert_eq!(t.g.obj(wurm[0]).controller, P0);
    assert_eq!(t.g.obj(scythe).attached_to, Some(wurm[0].into()));
}

#[test]
fn cards_found_by_one_ability_twice_are_played_in_an_order_the_player_chooses() {
    cr!("607.3");
    // Windbrisk Heights entering beside Elesh Norn, Mother of Machines ("If a permanent
    // entering causes a triggered ability of a permanent you control to trigger, that ability
    // triggers an additional time."): two cards exiled with it, and "the exiled card" is both.
    let mut t = TestGame::new(2);
    let elesh = t.battlefield(P0, "Elesh Norn, Mother of Machines");
    let others = [
        t.battlefield(P0, "Grizzly Bears"),
        t.battlefield(P0, "Hill Giant"),
    ];
    for _ in 0..4 {
        t.library_top(P0, "Llanowar Elves");
    }
    for _ in 0..4 {
        t.library_top(P0, "Craw Wurm");
    }
    t.lands(P0, "Plains", 1);
    let heights = t.hand(P0, "Windbrisk Heights");
    t.play_land(P0, heights).unwrap();
    t.resolve_all();
    let heights = t.g.current(heights);
    t.g.objects[heights.0 as usize].tapped = false;
    let attack = [
        (elesh, P1.into()),
        (others[0], P1.into()),
        (others[1], P1.into()),
    ];
    t.answer(
        P0,
        DecisionKind::Attackers,
        Answer::Attackers(attack.to_vec()),
    );
    t.advance_to(P0, Step::DeclareAttackers);
    t.answer(P0, DecisionKind::Order, Answer::Indices(vec![1, 0]));
    t.answer_yes(P0, true);
    t.answer_yes(P0, true);
    // (Its first activated ability makes mana.)
    t.activate(P0, heights, 1, &[]).unwrap();
    t.resolve();
    let spells: Vec<String> =
        t.g.stack
            .iter()
            .map(|s| t.g.obj(*s).chars.name.to_string())
            .collect();
    assert_eq!(spells, ["Llanowar Elves", "Craw Wurm"]);
}
