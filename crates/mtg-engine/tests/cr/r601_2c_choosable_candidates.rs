//! CR 601.2c: a target must be an appropriate choice, so a candidate that no legal set of
//! targets includes isn't offered: with "total mana value 3 or less", a card with mana value
//! 4; with "two target creature cards that share a creature type", a card that shares none
//! with any other. The same goes for choices that aren't targets: objects returned, found,
//! kept, cast or paid with a total ("total mana value 4 or less", "total mana value X").
//! `mtg-api` promises only legal options.

use mtg_engine::ability::{TargetGroup as G, TotalStat, Value};
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::eval::Ctx;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::target_groups::{group_ok, retain_choosable, retain_choosable_with};
use mtg_engine::testing::*;
use mtg_engine::types::{CardType, Color};
use mtg_engine::*;

fn e(id: ObjectId) -> Entity {
    Entity::Object(id)
}

/// The candidates of `p`'s target choices and choices of objects, in the order asked.
fn offers(t: &TestGame, p: PlayerId) -> Vec<Vec<Entity>> {
    t.asked()
        .into_iter()
        .filter(|(q, _)| *q == p)
        .filter_map(|(_, d)| match d {
            Decision::ChooseTargets { candidates, .. }
            | Decision::ChooseEntities { candidates, .. } => Some(candidates),
            _ => None,
        })
        .collect()
}

/// Asserts that `offer` is exactly these objects, in any order.
fn exactly(offer: &[Entity], want: &[ObjectId], why: &str) {
    let mut got = offer.to_vec();
    let mut want: Vec<Entity> = want.iter().map(|o| e(*o)).collect();
    got.sort();
    want.sort();
    assert_eq!(got, want, "{why}");
}

/// Casts `name` from P0's hand, paid with `lands` (a land name and how many), and resolves
/// the stack.
fn cast(t: &mut TestGame, name: &str, lands: &[(&str, usize)]) {
    for (l, n) in lands {
        t.lands(P0, l, *n);
    }
    let c = t.hand(P0, name);
    t.cast(P0, c).go();
    t.resolve_all();
}

#[test]
fn a_target_over_the_total_by_itself_isnt_offered() {
    // "Return up to three target creature cards with total mana value 3 or less from your
    // graveyard to the battlefield."
    cr!("601.2c", "115.1a");
    let mut t = TestGame::new(2);
    let elves = t.graveyard(P0, "Llanowar Elves");
    let bears = t.graveyard(P0, "Grizzly Bears");
    let courser = t.graveyard(P0, "Centaur Courser");
    t.graveyard(P0, "Hill Giant");
    t.answer_targets(P0, &[e(elves), e(bears)]);
    cast(&mut t, "Patch Up", &[("Plains", 3)]);
    exactly(&offers(&t, P0)[0], &[elves, bears, courser], "3 or less");
    assert!(t.on_battlefield(elves) && t.on_battlefield(bears));

    // With only a mana value 4 card there, it's cast without targets.
    let mut t = TestGame::new(2);
    let giant = t.graveyard(P0, "Hill Giant");
    t.answer_targets(P0, &[e(giant)]);
    cast(&mut t, "Patch Up", &[("Plains", 3)]);
    assert!(offers(&t, P0).is_empty(), "nothing to choose");
    assert!(!t.on_battlefield(giant) && t.in_graveyard(P0, "Patch Up"));
}

#[test]
fn a_negative_power_makes_room_for_a_greater_one() {
    // "Return any number of target creature cards with total power 10 or less from your
    // graveyard to the battlefield."
    cr!("601.2c", "107.1b");
    ruling!(
        "Reunion of the House",
        "can return any combination of creature cards whose powers total 10 or less"
    );
    for rumbler in [false, true] {
        let mut t = TestGame::new(2);
        let kraken = t.graveyard(P0, "Polar Kraken");
        t.graveyard(P0, "Phyrexian Dreadnought");
        let giant = t.graveyard(P0, "Hill Giant");
        let mut want = vec![giant];
        let mut chosen = vec![e(kraken)];
        if rumbler {
            // Power -1.
            let r = t.graveyard(P0, "Char-Rumbler");
            want.extend([r, kraken]);
            chosen.push(e(r));
        }
        t.answer_targets(P0, &chosen);
        cast(&mut t, "Reunion of the House", &[("Plains", 7)]);
        exactly(&offers(&t, P0)[0], &want, "total power 10 or less");
        // 11 alone is too much; 11 and -1 aren't.
        assert_eq!(t.on_battlefield(kraken), rumbler);
        assert!(!t.on_battlefield(giant));
    }
}

#[test]
fn a_target_without_a_partner_isnt_offered() {
    // "Return two target creature cards that share a creature type from your graveyard to
    // your hand."
    cr!("601.2c", "700.2a");
    ruling!(
        "Raise the Draugr",
        "the cards must share at least one creature type, such as Knight or Djinn"
    );
    let mut t = TestGame::new(2);
    let elves = t.graveyard(P0, "Llanowar Elves");
    let mystic = t.graveyard(P0, "Elvish Mystic");
    t.graveyard(P0, "Hill Giant");
    t.lands(P0, "Swamp", 2);
    let c = t.hand(P0, "Raise the Draugr");
    t.answer_targets(P0, &[e(elves), e(mystic)]);
    t.cast(P0, c).modes(&[1]).go();
    exactly(&offers(&t, P0)[0], &[elves, mystic], "no other Giant");
    t.resolve_all();
    assert!(t.in_hand(P0, "Llanowar Elves") && t.in_hand(P0, "Elvish Mystic"));
    assert!(t.in_graveyard(P0, "Hill Giant"));
}

#[test]
fn a_card_alone_in_its_graveyard_isnt_offered() {
    // "Exile X target cards from a single graveyard."
    cr!("601.2c", "115.1a", "107.3a");
    // X = 2, with one card in P1's graveyard, then two.
    for two in [false, true] {
        let mut t = TestGame::new(2);
        let [a, b] = ["Opt", "Grizzly Bears"].map(|n| t.graveyard(P0, n));
        let mut theirs = vec![t.graveyard(P1, "Hill Giant")];
        if two {
            theirs.push(t.graveyard(P1, "Craw Wurm"));
        }
        t.lands(P0, "Swamp", 3);
        let c = t.hand(P0, "Rats' Feast");
        t.answer_targets(P0, &[e(a), e(b)]);
        t.cast(P0, c).x(2).go();
        let want = if two {
            [vec![a, b], theirs].concat()
        } else {
            vec![a, b]
        };
        exactly(&offers(&t, P0)[0], &want, "two cards from one graveyard");
        t.resolve_all();
        assert!(t.in_exile("Opt") && t.in_exile("Grizzly Bears"));
        assert!(t.in_graveyard(P1, "Hill Giant"));
    }
    // X = 1: any card.
    let mut t = TestGame::new(2);
    let mine = ["Opt", "Grizzly Bears"].map(|n| t.graveyard(P0, n));
    let lone = t.graveyard(P1, "Hill Giant");
    t.lands(P0, "Swamp", 2);
    let c = t.hand(P0, "Rats' Feast");
    t.answer_targets(P0, &[e(lone)]);
    t.cast(P0, c).x(1).go();
    exactly(&offers(&t, P0)[0], &[mine[0], mine[1], lone], "one card");
    t.resolve_all();
    assert!(t.in_exile("Hill Giant") && t.graveyard_size(P0) == 3);
}

#[test]
fn a_permanent_that_shares_a_card_type_with_no_other_isnt_offered() {
    // Burglar's Plot: "Exchange control of two target nonland permanents that share a card
    // type."
    cr!("601.2c", "115.1a", "701.12b");
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let giant = t.battlefield(P1, "Hill Giant");
    t.battlefield(P1, "Glorious Anthem");
    t.lands(P0, "Island", 5);
    let c = t.hand(P0, "Bilbo, Luckwearer // Burglar's Plot");
    t.answer_targets(P0, &[e(bears), e(giant)]);
    t.cast(P0, c).method(CastMethod::Half(1)).go();
    exactly(&offers(&t, P0)[0], &[bears, giant], "no other enchantment");
    t.resolve_all();
    assert_eq!(t.obj_now(bears).controller, P1);
    assert_eq!(t.obj_now(giant).controller, P0);
    // With another enchantment, the two of them can be chosen.
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let giant = t.battlefield(P1, "Hill Giant");
    let anthem = t.battlefield(P1, "Glorious Anthem");
    let propaganda = t.battlefield(P0, "Propaganda");
    t.lands(P0, "Island", 5);
    let c = t.hand(P0, "Bilbo, Luckwearer // Burglar's Plot");
    t.answer_targets(P0, &[e(anthem), e(propaganda)]);
    t.cast(P0, c).method(CastMethod::Half(1)).go();
    let all = [bears, giant, anthem, propaganda];
    exactly(&offers(&t, P0)[0], &all, "two enchantments, two creatures");
    t.resolve_all();
    assert_eq!(t.obj_now(anthem).controller, P0);
    assert_eq!(t.obj_now(propaganda).controller, P1);
}

#[test]
fn every_relationship_offers_exactly_what_some_legal_choice_includes() {
    // Each relationship between targets, compared with trying every set of the candidates.
    cr!("601.2c", "107.1b");
    let mut t = TestGame::new(2);
    let cands: Vec<Entity> = [
        (P0, "Grizzly Bears"),
        (P1, "Hill Giant"),
        (P1, "Glorious Anthem"),
        (P0, "Ornithopter"),
        (P0, "Char-Rumbler"),
        (P1, "Llanowar Elves"),
        (P0, "Llanowar Elves"),
        (P0, "Breeding Pool"),
        (P1, "Forest"),
        (P1, "Universal Automaton"),
    ]
    .iter()
    .map(|(p, n)| e(t.battlefield(*p, n)))
    .collect();
    t.g.recompute();
    let n = |v: i32| Box::new(Value::Const(v));
    let stats = [
        TotalStat::ManaValue,
        TotalStat::Power,
        TotalStat::Toughness,
        TotalStat::PowerAndToughness,
    ];
    let mut kinds = vec![
        G::SameOwner,
        G::SameController,
        G::ShareCreatureType,
        G::ShareCardType,
        G::ShareCardTypeAmong(vec![CardType::Artifact, CardType::Enchantment]),
        G::SharePermanentType,
        G::ShareLandType,
        G::ShareNoCreatureType,
        G::DifferentControllers,
        G::DifferentNames,
        G::DifferentManaValues,
        G::DifferentPowers,
        G::EqualToughness,
        G::OnePerCardType,
        G::SameName,
        G::ShareColor,
        G::CardTypesAmong(n(2)),
        G::CardTypesAmong(n(4)),
        G::ManaSymbolsAmong(Color::Green, n(2)),
        G::ManaSymbolsAmong(Color::White, n(2)),
    ];
    for v in [-1, 0, 1, 3, 6, 9] {
        for s in stats {
            kinds.push(G::TotalAtMost(s, n(v)));
            kinds.push(G::TotalAtLeast(s, n(v)));
            kinds.push(G::TotalExactly(s, n(v)));
        }
    }
    let ctx = Ctx::new(None, P0);
    for g in &kinds {
        for (min, max) in [
            (0, 1),
            (1, 1),
            (0, 2),
            (2, 2),
            (1, 3),
            (3, 3),
            (4, 5),
            (0, 10),
        ] {
            let mut legal: Vec<Vec<Entity>> = Vec::new();
            for bits in 1u32..1 << cands.len() {
                if (min..=max).contains(&bits.count_ones()) {
                    let set: Vec<Entity> = (0..cands.len())
                        .filter(|i| bits >> i & 1 == 1)
                        .map(|i| cands[i])
                        .collect();
                    if group_ok(&t.g, g, &set, &ctx) {
                        legal.push(set);
                    }
                }
            }
            let including = |needed: &[Entity]| {
                let with =
                    |s: &&Vec<Entity>| needed.is_empty() || s.iter().any(|x| needed.contains(x));
                let mut v: Vec<Entity> = legal.iter().filter(with).flatten().copied().collect();
                v.sort();
                v.dedup();
                v
            };
            let (least, most) = (min as usize, max as usize);
            let mut got = cands.clone();
            retain_choosable(&t.g, g, &mut got, least, most, &ctx);
            got.sort();
            assert_eq!(got, including(&[]), "{g:?}, {min} to {max} targets");
            // Where one of some of them must be chosen: those that go with one, if any does.
            for needed in [&cands[..1], &cands[1..3], &cands[4..6], &cands[8..]] {
                let mut with = got.clone();
                retain_choosable_with(&t.g, g, &mut with, needed, (least, most), &ctx);
                with.sort();
                let want = match including(needed) {
                    v if v.is_empty() => got.clone(),
                    v => v,
                };
                assert_eq!(with, want, "{g:?}, {min} to {max} targets, {needed:?}");
            }
        }
    }
}

#[test]
fn a_target_that_must_be_chosen_still_goes_with_the_others() {
    // "Choose two target creatures controlled by different players. Return those creatures
    // to their owners' hands." with P1's Flagbearer: "While an opponent is choosing targets
    // as part of casting a spell they control ..., that player must choose at least one
    // Flagbearer on the battlefield if able."
    cr!("601.2c");
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let giant = t.battlefield(P1, "Hill Giant");
    let guard = t.battlefield(P1, "Coalition Honor Guard");
    t.lands(P0, "Island", 2);
    let c = t.hand(P0, "Run Away Together");
    t.answer_targets(P0, &[e(bears), e(guard)]);
    t.cast(P0, c).go();
    exactly(&offers(&t, P0)[0], &[bears, guard], "not two of P1's");
    t.resolve_all();
    assert!(!t.on_battlefield(guard) && t.in_hand(P1, "Coalition Honor Guard"));
    assert!(!t.on_battlefield(bears) && t.in_hand(P0, "Grizzly Bears"));
    assert!(t.on_battlefield(giant));

    // "Choose two target creatures controlled by the same player.": two of P1's, the Flagbearer
    // in the place of one of two others.
    let mut t = TestGame::new(2);
    for n in ["Grizzly Bears", "Hill Giant"] {
        t.battlefield(P0, n);
    }
    let guard = t.battlefield(P1, "Coalition Honor Guard");
    let theirs = ["Gray Ogre", "Craw Wurm"].map(|n| t.battlefield(P1, n));
    t.lands(P0, "Island", 2);
    t.lands(P0, "Swamp", 2);
    let c = t.hand(P0, "Barrin's Spite");
    t.answer_targets(P0, &theirs.map(e));
    let spell = t.cast(P0, c).go();
    let asked = offers(&t, P0);
    assert_eq!(asked.len(), 1);
    exactly(&asked[0], &[guard, theirs[0], theirs[1]], "P1's creatures");
    let targets = |t: &TestGame, spell: ObjectId| {
        t.g.obj(spell).stack.as_ref().unwrap().chosen[0].targets[0].clone()
    };
    assert_eq!(targets(&t, spell), [e(guard), e(theirs[1])]);

    // Two of P2's, which cost {2} more to target than there is mana for (Callaphe, Beloved of
    // the Sea: "Creatures and enchantments you control have 'Spells your opponents cast that
    // target this permanent cost {1} more to cast.'"): neither can go with it, so the player
    // chooses another that can.
    interp!("together-targets-replaced-by-the-first-group");
    let mut t = TestGame::new(3);
    let guard = t.battlefield(P1, "Coalition Honor Guard");
    let theirs = ["Gray Ogre", "Craw Wurm"].map(|n| t.battlefield(P1, n));
    let dear = ["Callaphe, Beloved of the Sea", "Hill Giant"].map(|n| t.battlefield(P2, n));
    t.lands(P0, "Island", 2);
    t.lands(P0, "Swamp", 2);
    let c = t.hand(P0, "Barrin's Spite");
    t.answer_targets(P0, &dear.map(e));
    t.answer_targets(P0, &[e(theirs[1])]);
    let spell = t.cast(P0, c).go();
    let asked = offers(&t, P0);
    assert_eq!(asked.len(), 2);
    exactly(&asked[0], &[guard, theirs[0], theirs[1]], "P1's creatures");
    exactly(&asked[1], &theirs, "P1's others");
    assert_eq!(targets(&t, spell), [e(guard), e(theirs[1])]);
}

#[test]
fn a_new_target_no_final_set_can_have_isnt_offered() {
    // Rats' Feast with X = 2, copied: "You may choose new targets for the copy."
    cr!("115.7d", "115.7e", "707.10c");
    ruling!(
        "Twincast",
        "You may change any number of the targets, including all of them or none of them."
    );
    // P1's graveyard holds one card, then two.
    for two in [false, true] {
        let mut t = TestGame::new(2);
        let mine = ["Opt", "Grizzly Bears", "Shock"].map(|n| t.graveyard(P0, n));
        let mut theirs = vec![t.graveyard(P1, "Hill Giant")];
        if two {
            theirs.push(t.graveyard(P1, "Craw Wurm"));
        }
        t.lands(P0, "Swamp", 3);
        t.lands(P0, "Island", 2);
        let c = t.hand(P0, "Rats' Feast");
        t.answer_targets(P0, &[e(mine[0]), e(mine[1])]);
        let feast = t.cast(P0, c).x(2).go();
        let twin = t.hand(P0, "Twincast");
        t.cast(P0, twin).target(feast).go();
        // The first of the copy's targets becomes a card in P1's graveyard if two are
        // there, then the second can only be the other one.
        let new = if two { theirs.clone() } else { vec![mine[2]] };
        t.answer_yes(P0, true);
        for x in &new {
            t.answer_targets(P0, &[e(*x)]);
        }
        let before = offers(&t, P0).len();
        t.resolve();
        let asked = offers(&t, P0).split_off(before);
        let first = if two {
            [vec![mine[1], mine[2]], theirs.clone()].concat()
        } else {
            vec![mine[1], mine[2]]
        };
        exactly(&asked[0], &first, "the first new target");
        if two {
            exactly(&asked[1], &theirs[1..], "from the same graveyard");
        }
        t.resolve();
        let gone = if two { &theirs[..] } else { &mine[1..] };
        for x in gone {
            assert_eq!(t.zone(t.g.current(*x)), Zone::Exile);
        }
        assert!(t.in_graveyard(P0, "Opt"), "the original hasn't resolved");
    }
}

#[test]
fn choices_of_objects_within_a_total() {
    cr!("608.2d", "701.23b");
    // "Mill three cards, then return any number of artifact creature cards with total mana
    // value 6 or less from your graveyard to the battlefield."
    let mut t = TestGame::new(2);
    let memnite = t.graveyard(P0, "Memnite");
    let golem = t.graveyard(P0, "Stone Golem");
    t.graveyard(P0, "Darksteel Colossus");
    for _ in 0..3 {
        t.library_top(P0, "Plains");
    }
    t.answer_choose(P0, &[e(memnite), e(golem)]);
    t.enter(P0, "Technomancer");
    t.resolve_all();
    exactly(
        offers(&t, P0).last().unwrap(),
        &[memnite, golem],
        "6 or less",
    );
    assert!(t.on_battlefield(memnite) && t.on_battlefield(golem));

    // "Search your library for any number of creature cards with total mana value 6 or
    // less, put them onto the battlefield, then shuffle."
    let mut t = TestGame::new(2);
    let hulk = t.battlefield(P0, "Protean Hulk");
    let elves = t.library_top(P0, "Llanowar Elves");
    let titan = t.library_top(P0, "Primeval Titan");
    t.library_top(P0, "Autochthon Wurm");
    t.answer_choose(P0, &[e(elves)]);
    t.g.destroy(hulk, None);
    t.resolve_all();
    exactly(offers(&t, P0).last().unwrap(), &[elves, titan], "6 or less");
    assert!(t.on_battlefield(elves) && !t.on_battlefield(titan));

    // "Look at the top eight cards of your library. Put up to two creature cards with total
    // mana value 6 or less from among them onto the battlefield ..."
    let mut t = TestGame::new(2);
    let bears = t.library_top(P0, "Grizzly Bears");
    let titan = t.library_top(P0, "Primeval Titan");
    t.library_top(P0, "Autochthon Wurm");
    t.answer_choose(P0, &[e(bears)]);
    cast(&mut t, "Michelangelo's Technique", &[("Forest", 5)]);
    exactly(&offers(&t, P0)[0], &[bears, titan], "6 or less");
    assert!(t.on_battlefield(bears) && !t.on_battlefield(titan));
}

#[test]
fn creatures_kept_within_a_total_power() {
    // "Each player chooses any number of creatures they control with total power 4 or less,
    // then sacrifices all other creatures they control."
    cr!("608.2d", "107.1b");
    ruling!(
        "Slaughter the Strong",
        "This can cause creatures with power 5 or greater to survive."
    );
    let mut t = TestGame::new(2);
    let mine: Vec<ObjectId> = ["Char-Rumbler", "Serra Avatar", "Air Elemental", "Craw Wurm"]
        .iter()
        .map(|n| t.battlefield(P0, n))
        .collect();
    t.g.player_mut(P0).life = 5;
    t.g.dirty = true;
    let angel = t.battlefield(P1, "Baneslayer Angel");
    let bears = t.battlefield(P1, "Grizzly Bears");
    // P0: powers -1, 5 (P0's life total), 4 and 6.
    t.answer_choose(P0, &[e(mine[0]), e(mine[1])]);
    t.answer_choose(P1, &[e(bears)]);
    cast(&mut t, "Slaughter the Strong", &[("Plains", 3)]);
    exactly(&offers(&t, P0)[0], &mine[..3], "5 - 1 is 4, 6 - 1 is 5");
    exactly(
        &offers(&t, P1)[0],
        &[bears],
        "no negative power to go with 5",
    );
    assert!(t.on_battlefield(mine[0]) && t.on_battlefield(mine[1]));
    assert!(!t.on_battlefield(mine[2]) && !t.on_battlefield(mine[3]));
    assert!(t.on_battlefield(bears) && !t.on_battlefield(angel));
}

#[test]
fn a_cost_with_an_exact_total() {
    // "{2}{W}, {T}, Exile one or more other artifacts you control with total mana value X:
    // Return target artifact card with mana value X or less from your graveyard to the
    // battlefield."
    cr!("601.2h", "602.2b", "107.3a");
    let mut t = TestGame::new(2);
    let foundry = t.battlefield(P0, "Fabrication Foundry");
    t.lands(P0, "Plains", 3);
    t.battlefield(P0, "Bonesplitter");
    let mace = t.battlefield(P0, "Vulshok Morningstar");
    t.battlefield(P0, "Jalum Tome");
    let thopter = t.battlefield(P0, "Ornithopter");
    t.battlefield(P0, "Icy Manipulator");
    let stone = t.graveyard(P0, "Millstone");
    // X = 2: mana values 1, 2, 3, 0 and 4. No other 1 goes with the first.
    t.answer(P0, DecisionKind::X, Answer::Number(2));
    t.answer_choose(P0, &[e(mace)]);
    t.activate(P0, foundry, 1, &[e(stone)]).unwrap();
    exactly(
        offers(&t, P0).last().unwrap(),
        &[mace, thopter],
        "a total of 2",
    );
    assert_eq!(t.zone(t.g.current(mace)), Zone::Exile);
    // X = 3: 3, or 1 and 2, with or without the 0.
    let mut t = TestGame::new(2);
    let foundry = t.battlefield(P0, "Fabrication Foundry");
    t.lands(P0, "Plains", 3);
    let all: Vec<ObjectId> = [
        "Bonesplitter",
        "Vulshok Morningstar",
        "Jalum Tome",
        "Ornithopter",
        "Icy Manipulator",
    ]
    .iter()
    .map(|n| t.battlefield(P0, n))
    .collect();
    let stone = t.graveyard(P0, "Millstone");
    t.answer(P0, DecisionKind::X, Answer::Number(3));
    t.answer_choose(P0, &[e(all[0]), e(all[1])]);
    t.activate(P0, foundry, 1, &[e(stone)]).unwrap();
    exactly(offers(&t, P0).last().unwrap(), &all[..4], "a total of 3");
    for o in &all[..2] {
        assert_eq!(t.zone(t.g.current(*o)), Zone::Exile);
    }
}

#[test]
fn spells_cast_within_a_total() {
    // "When this creature leaves the battlefield, exile the top ten cards of your library.
    // You may cast any number of spells with total mana value 10 or less from among them
    // without paying their mana costs."
    cr!("601.3e", "608.2g");
    ruling!(
        "Primeval Spawn",
        "you may cast the back face of a modal double-faced card or either face of a split card as long as the spells you are casting together have a total mana value of 10 or less"
    );
    let mut t = TestGame::new(2);
    let spawn = t.battlefield(P0, "Primeval Spawn");
    for _ in 0..7 {
        t.library_top(P0, "Forest");
    }
    let bears = t.library_top(P0, "Grizzly Bears");
    t.library_top(P0, "Autochthon Wurm");
    // Halves with mana values 4 and 6.
    t.library_top(P0, "Commit // Memory");
    t.answer_choose_moved(P0, &[e(bears)]);
    t.g.destroy(spawn, None);
    t.resolve_all();
    let offer = offers(&t, P0).into_iter().last().unwrap();
    let mut names: Vec<_> = offer
        .iter()
        .map(|x| {
            t.obj(x.object().unwrap())
                .card
                .as_ref()
                .unwrap()
                .name
                .to_string()
        })
        .collect();
    names.sort();
    assert_eq!(names, ["Commit // Memory", "Grizzly Bears"], "10 or less");
    assert!(t.on_battlefield(bears) && t.in_exile("Autochthon Wurm"));
}
