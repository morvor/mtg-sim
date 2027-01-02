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
    mutate(t, p, "Gemrazer", creature, true);
    assert_eq!(t.g.obj(creature).chars.name, "Gemrazer");
    creature
}

/// `p` casts the creature `card` for its mutate cost, and puts it on top of or under their
/// `creature`.
fn mutate(t: &mut TestGame, p: PlayerId, card: &str, creature: ObjectId, on_top: bool) {
    // (A creature spell: in its controller's main phase.)
    let active = t.g.turn.active;
    t.set_step(p, Step::PrecombatMain);
    let spell = t.hand(p, card);
    let pool = &mut t.g.players[p.idx()].mana_pool;
    let before = pool.clone();
    for m in [ManaType::W, ManaType::U, ManaType::G] {
        pool.add_type(m, 3);
    }
    t.g.turn.priority = Some(p);
    t.cast(p, spell)
        .method(CastMethod::Keyword(KeywordKind::Mutate))
        .target(creature)
        .go();
    t.g.players[p.idx()].mana_pool = before;
    t.answer(p, DecisionKind::Option, Answer::Index(usize::from(!on_top)));
    t.resolve_all();
    assert!(merge::is_merged(&t.g, creature), "{}", t.dump_log());
    t.set_step(active, Step::PrecombatMain);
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

/// `p` casts `spell` with the lands it needs, targeting `target`.
fn resolve_at(t: &mut TestGame, p: PlayerId, spell: &str, lands: &[&str], target: ObjectId) {
    for land in lands {
        t.lands(p, land, 1);
    }
    let spell = t.hand(p, spell);
    t.g.turn.priority = Some(p);
    t.cast(p, spell).target(target).go();
    t.resolve_all();
}

#[test]
fn an_if_about_a_returned_creature_is_asked_of_each_of_its_cards() {
    cr!("731.3c");
    interp!("an-if-about-the-cards-of-one-permanent-is-asked-of-each");
    ruling!(
        "Essence Flux",
        "Essence Flux checks whether the creature is a Spirit after it has returned from exile."
    );
    // Essence Flux: "Exile target creature you control, then return that card to the
    // battlefield under its owner's control. If it's a Spirit, put a +1/+1 counter on it."
    for on_top in [true, false] {
        let mut t = TestGame::new(2);
        let spirit = t.battlefield(P0, "Abuelo, Ancestral Echo");
        mutate(&mut t, P0, "Sea-Dasher Octopus", spirit, on_top);
        resolve_at(&mut t, P0, "Essence Flux", &["Island"], spirit);
        for (name, counters) in [("Abuelo, Ancestral Echo", 1), ("Sea-Dasher Octopus", 0)] {
            let back = t.named_on_battlefield(name);
            assert_eq!(back.len(), 1, "{name}");
            assert_eq!(t.counters(back[0], counters::PLUS1), counters, "{name}");
        }
    }
    // Splash Portal: "Exile target creature you control, then return it to the battlefield
    // under its owner's control. If that creature is a Bird, Frog, Otter, or Rat, draw a
    // card." One card for one Bird among them (for two: the next test).
    for (mutating, creature, drawn) in [
        ("Vulpikeet", "Memnite", 1),
        ("Gemrazer", "Birds of Paradise", 1),
        ("Gemrazer", "Memnite", 0),
    ] {
        let mut t = TestGame::new(2);
        let id = t.battlefield(P0, creature);
        mutate(&mut t, P0, mutating, id, true);
        resolve_at(&mut t, P0, "Splash Portal", &["Island"], id);
        assert_eq!(t.named_on_battlefield(creature).len(), 1);
        assert_eq!(t.hand_size(P0), drawn, "{mutating}, {creature}");
    }
}

#[test]
fn only_the_creature_card_of_a_melded_creature_returns_with_a_counter() {
    cr!("713.8c");
    interp!("an-if-about-the-cards-of-one-permanent-is-asked-of-each");
    // Teferi's Time Twist: "Exile target permanent you control. Return that card to the
    // battlefield under its owner's control at the beginning of the next end step. If it
    // enters as a creature, it enters with an additional +1/+1 counter on it." Hanweir
    // Battlements is a land card.
    let mut t = TestGame::new(2);
    let whole = township(&mut t, P0);
    resolve_at(
        &mut t,
        P0,
        "Teferi's Time Twist",
        &["Island", "Island"],
        whole,
    );
    t.advance_to(P0, Step::End);
    t.settle();
    t.resolve_all();
    for (name, counters) in [("Hanweir Garrison", 1), ("Hanweir Battlements", 0)] {
        let back = t.named_on_battlefield(name);
        assert_eq!(back.len(), 1, "{name}");
        assert_eq!(t.counters(back[0], counters::PLUS1), counters, "{name}");
    }
}

#[test]
fn a_card_is_drawn_once_though_both_cards_of_the_creature_are_birds() {
    cr!("731.3c");
    interp!("one-card-drawn-though-both-cards-of-the-permanent-qualify");
    // Splash Portal's "draw a card" isn't an action taken upon the creatures: one card for the
    // two Birds that return, whichever was on top.
    for on_top in [true, false] {
        let mut t = TestGame::new(2);
        let birds = t.battlefield(P0, "Birds of Paradise");
        mutate(&mut t, P0, "Vulpikeet", birds, on_top);
        resolve_at(&mut t, P0, "Splash Portal", &["Island"], birds);
        for name in ["Birds of Paradise", "Vulpikeet"] {
            assert_eq!(t.named_on_battlefield(name).len(), 1, "{name}");
        }
        assert_eq!(t.hand_size(P0), 1);
    }
}

#[test]
fn the_creature_card_of_a_melded_creature_comes_back_as_a_zombie() {
    cr!("713.8c");
    interp!("an-if-about-the-cards-of-one-permanent-is-asked-of-each");
    // Lim-Dûl the Necromancer: "Whenever a creature an opponent controls dies, you may pay
    // {1}{B}. If you do, return that card to the battlefield under your control. If it's a
    // creature, it's a Zombie in addition to its other creature types."
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Lim-Dûl the Necromancer");
    t.lands(P0, "Swamp", 2);
    let creature = township(&mut t, P1);
    t.g.destroy(creature, None);
    t.answer_yes(P0, true);
    t.resolve_all();
    for (name, zombie) in [("Hanweir Garrison", true), ("Hanweir Battlements", false)] {
        let back = t.named_on_battlefield(name);
        assert_eq!(back.len(), 1, "{name}");
        assert_eq!(t.g.obj(back[0]).controller, P0);
        assert_eq!(
            t.g.obj(back[0]).chars.has_subtype("Zombie"),
            zombie,
            "{name}"
        );
    }
}

#[test]
fn only_the_cards_it_is_true_of_are_moved() {
    cr!("731.3c");
    interp!("an-if-about-the-cards-of-one-permanent-is-asked-of-each");
    ruling!(
        "Oathkeeper, Takeno's Daisho",
        "Oathkeeper's second ability checks whether the card's creature type is Samurai, not whether the creature was a Samurai when it left the battlefield."
    );
    // Oathkeeper: "Whenever equipped creature dies, return that card to the battlefield under
    // your control if it's a Samurai card."
    for on_top in [true, false] {
        let mut t = TestGame::new(2);
        let samurai = t.battlefield(P0, "Kitsune Blademaster");
        mutate(&mut t, P0, "Gemrazer", samurai, on_top);
        let oathkeeper = t.battlefield(P0, "Oathkeeper, Takeno's Daisho");
        t.g.attach(oathkeeper, samurai.into());
        t.g.destroy(samurai, None);
        t.resolve_all();
        assert_eq!(t.named_on_battlefield("Kitsune Blademaster").len(), 1);
        assert_eq!(count(&t, Zone::Graveyard(P0), "Gemrazer"), 1);
    }
    // A manifested Lightning Bolt with a creature card under it, face down too (CR 731.2f).
    let face_down = |t: &mut TestGame| {
        t.library_top(P0, "Lightning Bolt");
        let manifest = t.hand(P0, "Soul Summons");
        t.lands(P0, "Plains", 2);
        t.cast(P0, manifest).go();
        t.resolve_all();
        let bolt = t.g.battlefield.iter().copied();
        let bolt = bolt.into_iter().find(|o| t.g.obj(*o).face_down).unwrap();
        mutate(t, P0, "Sea-Dasher Octopus", bolt, false);
        assert!(t.g.obj(bolt).face_down);
        t.g.destroy(bolt, None);
        t.resolve_all();
    };
    // Yarus, Roar of the Old Gods: "Whenever a face-down creature you control dies, return it
    // to the battlefield face down under its owner's control if it's a permanent card, then
    // turn it face up."
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Yarus, Roar of the Old Gods");
    face_down(&mut t);
    let octopus = t.named_on_battlefield("Sea-Dasher Octopus");
    assert_eq!(octopus.len(), 1);
    assert!(!t.g.obj(octopus[0]).face_down);
    assert_eq!(count(&t, Zone::Graveyard(P0), "Lightning Bolt"), 1);
    // Cryptic Pursuit: "Whenever a face-down creature you control dies, exile it if it's an
    // instant or sorcery card. You may cast that card until the end of your next turn."
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Cryptic Pursuit");
    face_down(&mut t);
    assert_eq!(count(&t, Zone::Graveyard(P0), "Sea-Dasher Octopus"), 1);
    let bolt = t.g.find_in_zone(Zone::Exile, "Lightning Bolt");
    assert_eq!(bolt.len(), 1);
    t.lands(P0, "Mountain", 1);
    t.cast(P0, bolt[0]).target(P1).go();
    t.resolve_all();
    assert_eq!(t.life(P1), 17);
}

#[test]
fn an_if_about_an_exiled_creature_is_asked_of_each_of_its_cards() {
    cr!("731.3c", "702.62a");
    interp!("an-if-about-the-cards-of-one-permanent-is-asked-of-each");
    // Deicide: "Exile target enchantment. If the exiled card is a God card, search its
    // controller's graveyard, hand, and library for any number of cards with the same name as
    // that card and exile them. Then that player shuffles."
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Khalni Hydra"); // (Eight {G}: Nylea is a creature.)
    let god = t.battlefield(P1, "Nylea, Keen-Eyed");
    mutate(&mut t, P1, "Gemrazer", god, false);
    for name in ["Nylea, Keen-Eyed", "Gemrazer"] {
        t.graveyard(P1, name);
    }
    resolve_at(&mut t, P0, "Deicide", &["Plains", "Plains"], god);
    assert_eq!(count(&t, Zone::Exile, "Nylea, Keen-Eyed"), 2);
    assert_eq!(count(&t, Zone::Exile, "Gemrazer"), 1);
    assert_eq!(count(&t, Zone::Graveyard(P1), "Gemrazer"), 1);
    // Suspend: "Exile target creature and put two time counters on it. If it doesn't have
    // suspend, it gains suspend." Riftwing Cloudskate has it: one time counter is removed
    // from each at the beginning of its owner's upkeep.
    let mut t = TestGame::new(2);
    let creature = t.battlefield(P1, "Riftwing Cloudskate");
    mutate(&mut t, P1, "Gemrazer", creature, true);
    resolve_at(&mut t, P0, "Suspend", &["Island"], creature);
    t.advance_to(P1, Step::Upkeep);
    t.resolve_all();
    for name in ["Riftwing Cloudskate", "Gemrazer"] {
        let exiled = t.g.find_in_zone(Zone::Exile, name);
        assert_eq!(exiled.len(), 1, "{name}");
        assert_eq!(t.counters(exiled[0], "time"), 1, "{name}");
    }
}

#[test]
fn what_is_done_otherwise_is_done_with_the_other_cards() {
    cr!("731.3c", "608.2c");
    interp!("an-if-about-the-cards-of-one-permanent-is-asked-of-each");
    // No card has an "Otherwise" that could be done with one of the cards only (Hallowed
    // Respite asks who controls the returned creature), so here are two that do.
    let returned = |otherwise: &str| {
        let text = format!(
            "Exile target creature you control, then return that card to the battlefield under \
             its owner's control. {otherwise}"
        );
        let mut t = TestGame::new(2);
        let spirit = t.battlefield(P0, "Abuelo, Ancestral Echo");
        mutate(&mut t, P0, "Sea-Dasher Octopus", spirit, true);
        let flux =
            super::r105_util::card_from_text("Half an Essence Flux", "{U}", "Instant", None, &text);
        let flux = t.custom(P0, flux, Zone::Hand(P0));
        t.lands(P0, "Island", 1);
        t.cast(P0, flux).target(spirit).go();
        t.resolve_all();
        t
    };
    let t = returned("If it's a Spirit, put a +1/+1 counter on it. Otherwise, tap it.");
    for (name, spirit) in [
        ("Abuelo, Ancestral Echo", true),
        ("Sea-Dasher Octopus", false),
    ] {
        let back = t.named_on_battlefield(name)[0];
        assert_eq!(
            t.counters(back, counters::PLUS1),
            u32::from(spirit),
            "{name}"
        );
        assert_eq!(t.g.obj(back).tapped, !spirit, "{name}");
    }
    // What follows is about both again.
    for otherwise in ["", " Otherwise, tap it."] {
        let t = returned(&format!(
            "If it's a Spirit, put a +1/+1 counter on it.{otherwise} It gains haste until end of \
             turn."
        ));
        for name in ["Abuelo, Ancestral Echo", "Sea-Dasher Octopus"] {
            let back = t.named_on_battlefield(name)[0];
            assert!(
                t.g.obj(back).has_keyword(KeywordKind::Haste),
                "{name}{otherwise}"
            );
        }
    }
    // What isn't done with the cards: one of them is a Spirit, so it's not otherwise.
    let t = returned("If it's a Spirit, you gain 1 life. Otherwise, you lose 3 life.");
    assert_eq!(t.life(P0), 21);
}

/// The permanent with that name.
fn the_one(t: &TestGame, name: &str) -> ObjectId {
    let all = t.named_on_battlefield(name);
    assert_eq!(all.len(), 1, "{name}");
    all[0]
}

/// "That creature", to which Gift of Immortality goes back at the next end step, is both
/// cards of a melded creature: only the creature card of the two can be enchanted by it.
#[test]
fn an_aura_goes_back_to_the_card_of_a_melded_creature_it_can_enchant() {
    cr!("713.8c", "303.4d", "303.4i");
    let mut t = TestGame::new(2);
    let whole = township(&mut t, P0);
    let gift = t.battlefield(P0, "Gift of Immortality");
    assert!(t.g.attach(gift, Entity::Object(whole)));
    t.g.destroy(whole, None);
    t.resolve_all();
    let garrison = the_one(&t, "Hanweir Garrison");
    the_one(&t, "Hanweir Battlements");
    t.advance_to_step(Step::End);
    t.resolve_all();
    let gift = the_one(&t, "Gift of Immortality");
    assert_eq!(t.g.obj(gift).attached_to, Some(Entity::Object(garrison)));
}

/// Of a mutated creature's cards it may enchant either: its controller chooses.
#[test]
fn an_aura_goes_back_to_either_card_of_a_mutated_creature() {
    cr!("731.3c", "303.4d");
    for choice in ["Gemrazer", "Grizzly Bears"] {
        let mut t = TestGame::new(2);
        let whole = gemrazer_over_bears(&mut t, P0);
        let gift = t.battlefield(P0, "Gift of Immortality");
        assert!(t.g.attach(gift, Entity::Object(whole)));
        t.g.destroy(whole, None);
        t.resolve_all();
        let chosen = the_one(&t, choice);
        t.advance_to_step(Step::End);
        t.answer_choose(P0, &[Entity::Object(chosen)]);
        t.resolve_all();
        let gift = the_one(&t, "Gift of Immortality");
        assert_eq!(t.g.obj(gift).attached_to, Some(Entity::Object(chosen)));
    }
}

/// Flickerform has every Aura that was on a melded creature come back attached to "that
/// creature": each goes to one of the two cards that it can enchant, and the player who
/// controls an Aura, not the effect, chooses when it can enchant both. (So a judge of the
/// rules forum answered for Flickerform: apps.magicjudges.org/forum/topic/36124, 2017.)
#[test]
fn each_aura_goes_back_to_the_card_its_own_controller_chooses() {
    cr!("713.8c", "303.4d", "303.4i");
    for choice in ["Hanweir Garrison", "Hanweir Battlements"] {
        let mut t = TestGame::new(2);
        let whole = township(&mut t, P0);
        let form = t.battlefield(P0, "Flickerform");
        // "Enchant permanent": it could enchant the land too.
        let fetters = t.battlefield(P1, "Faith's Fetters");
        for aura in [form, fetters] {
            assert!(t.g.attach(aura, Entity::Object(whole)));
        }
        t.lands(P0, "Plains", 4);
        t.activate(P0, form, 0, &[]).unwrap();
        t.resolve_all();
        assert_eq!(count(&t, Zone::Exile, "Flickerform"), 1);
        let card = (t.g.exile.iter().copied())
            .find(|c| &*t.g.obj(*c).chars.name == choice)
            .unwrap();
        t.advance_to_step(Step::End);
        let from = t.asked().len();
        t.answer_choose_moved(P1, &[Entity::Object(card)]);
        t.resolve_all();
        let [garrison, chosen] = ["Hanweir Garrison", choice].map(|n| the_one(&t, n));
        let on = |t: &TestGame, aura: &str| t.g.obj(the_one(t, aura)).attached_to;
        assert_eq!(on(&t, "Flickerform"), Some(Entity::Object(garrison)));
        assert_eq!(on(&t, "Faith's Fetters"), Some(Entity::Object(chosen)));
        assert_eq!(t.g.obj(the_one(&t, "Faith's Fetters")).controller, P1);
        // One question, to the player whose Aura it is.
        let asked: Vec<_> = (t.asked().split_off(from).into_iter())
            .filter_map(|(p, d)| match d {
                Decision::ChooseEntities { candidates, .. } => Some((p, candidates.len())),
                _ => None,
            })
            .collect();
        assert_eq!(asked, [(P1, 2)]);
    }
}

/// The same with an effect whose source is none of the Auras: Tawnos's Coffin.
#[test]
fn auras_exiled_with_a_mutated_creature_go_back_to_different_cards_of_it() {
    cr!("731.3c", "303.4d");
    let mut t = TestGame::new(2);
    // (Gemrazer would destroy the Coffin as it mutates.)
    let whole = gemrazer_over_bears(&mut t, P1);
    let coffin = t.battlefield(P0, "Tawnos's Coffin");
    t.lands(P0, "Wastes", 3);
    for (p, aura) in [(P0, "Pacifism"), (P1, "Holy Strength")] {
        let aura = t.battlefield(p, aura);
        assert!(t.g.attach(aura, Entity::Object(whole)));
    }
    t.activate(P0, coffin, 0, &[Entity::Object(whole)]).unwrap();
    t.resolve_all();
    let exiled = |t: &TestGame, name: &str| {
        let mut all = t.g.exile.iter().copied();
        all.find(|c| &*t.g.obj(*c).chars.name == name).unwrap()
    };
    let [gemrazer, bears] = ["Gemrazer", "Grizzly Bears"].map(|n| exiled(&t, n));
    t.answer_choose_moved(P0, &[Entity::Object(gemrazer)]);
    t.answer_choose_moved(P1, &[Entity::Object(bears)]);
    t.g.untap(coffin);
    t.resolve_all();
    for (aura, creature) in [("Pacifism", "Gemrazer"), ("Holy Strength", "Grizzly Bears")] {
        let [aura, creature] = [aura, creature].map(|n| the_one(&t, n));
        assert_eq!(t.g.obj(aura).attached_to, Some(Entity::Object(creature)));
    }
}
