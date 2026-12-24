//! CR 118.3, 601.2h, 702.24a: the parts of one cost are paid together or not at all. Two parts
//! can't be paid with the same card or counter, and a player who can't draw all the cards a
//! cost has them draw can't pay it. What a spell's repeatable additional costs could be paid
//! with decides which spells are listed as castable and how often the cost is offered.

use mtg_engine::card::card;
use mtg_engine::decision::{Action, Answer, Decision};
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

fn supported(name: &str) {
    let c = card(name);
    assert!(c.is_fully_supported(), "{name}: {:?}", c.unsupported_text());
}

/// Whether casting `card` this way is among P0's legal actions.
fn listed(t: &mut TestGame, card: ObjectId, method: CastMethod) -> bool {
    let cast = Action::Cast { card, method };
    t.g.legal_actions(P0).contains(&cast)
}

/// The greatest numbers of times P0 was offered to pay a repeatable cost.
fn most_offered(t: &TestGame) -> Vec<Option<u32>> {
    t.asked()
        .into_iter()
        .filter_map(|(_, d)| match d {
            Decision::OptionalCost {
                repeatable: true,
                max,
                ..
            } => Some(max),
            _ => None,
        })
        .collect()
}

fn asked_to_pay(t: &TestGame) -> bool {
    let mut asked = t.asked().into_iter();
    asked.any(|(p, d)| p == P0 && matches!(d, Decision::YesNo { .. }))
}

#[test]
fn jotun_grunt_needs_two_cards_from_a_single_graveyard_for_each_age_counter() {
    // "Cumulative upkeep—Put two cards from a single graveyard on the bottom of their
    // owner's library."
    cr!("118.3", "702.24a");
    ruling!(
        "Jötun Grunt",
        "However, you can’t put five cards from your graveyard on the bottom of your library and one card from your opponent’s graveyard on the bottom of their library."
    );
    supported("Jötun Grunt");
    // (Age counters to pay for, cards in P0's graveyard, in P1's, whether that pays.)
    for (age, mine, theirs, pays) in [
        (3, 5, 1, false),
        (3, 4, 2, true),
        (3, 5, 2, true),
        (3, 3, 3, false),
        (2, 2, 0, false),
        (2, 3, 0, false),
        (2, 3, 1, false),
        (2, 4, 0, true),
        (2, 2, 2, true),
        (1, 1, 1, false),
        (1, 0, 2, true),
    ] {
        let case = format!("{age} age counters, {mine} and {theirs} cards");
        let mut t = TestGame::new(2);
        t.set_step(P1, Step::Cleanup);
        let grunt = t.battlefield(P0, "Jötun Grunt");
        if age > 1 {
            t.g.add_counters(Entity::Object(grunt), "age", age - 1, None);
        }
        for _ in 0..mine {
            t.graveyard(P0, "Grizzly Bears");
        }
        for _ in 0..theirs {
            t.graveyard(P1, "Grizzly Bears");
        }
        t.answer_yes(P0, true);
        t.advance_to(P0, Step::Draw);
        assert_eq!(asked_to_pay(&t), pays, "{case}");
        assert_eq!(t.on_battlefield(grunt), pays, "{case}");
        // Nothing is moved for a payment that can't be made in full.
        let left = t.graveyard_size(P0) + t.graveyard_size(P1);
        let expected = if pays {
            mine + theirs - 2 * age as usize
        } else {
            mine + theirs + 1
        };
        assert_eq!(left, expected, "{case}");
    }
}

#[test]
fn psychic_vortex_needs_every_draw_its_age_counters_ask_for() {
    // "Cumulative upkeep—Draw a card." with "Each player can't draw more than one card each
    // turn." and "Each opponent can't draw more than one card each turn."
    cr!("121.2b", "702.24a");
    interp!("drawing-once-for-each-age-counter-is-drawing-multiple-cards");
    ruling!(
        "Psychic Vortex",
        "Psychic Vortex’s cumulative upkeep ability has you draw cards as a cost"
    );
    supported("Psychic Vortex");
    for (limit, whose) in [
        ("Spirit of the Labyrinth", P0),
        ("Narset, Parter of Veils", P1),
        ("Leovold, Emissary of Trest", P1),
    ] {
        supported(limit);
        for (age, pays) in [(1, true), (2, false), (3, false)] {
            let mut t = TestGame::new(2);
            t.set_step(P1, Step::Cleanup);
            let vortex = t.battlefield(P0, "Psychic Vortex");
            t.battlefield(whose, limit);
            if age > 1 {
                t.g.add_counters(Entity::Object(vortex), "age", age - 1, None);
            }
            let hand = t.hand_size(P0);
            t.answer_yes(P0, true);
            t.advance_to(P0, Step::Upkeep);
            t.resolve_all();
            assert_eq!(asked_to_pay(&t), pays, "{limit}, {age}");
            assert_eq!(t.on_battlefield(vortex), pays, "{limit}, {age}");
            // No card is drawn for a payment that can't be made in full.
            assert_eq!(t.hand_size(P0), hand + usize::from(pays), "{limit}, {age}");
        }
    }
    // Without a limit, or with one that doesn't apply to P0, any number of draws pays.
    let mut t = TestGame::new(2);
    t.set_step(P1, Step::Cleanup);
    let vortex = t.battlefield(P0, "Psychic Vortex");
    t.battlefield(P0, "Narset, Parter of Veils");
    t.g.add_counters(Entity::Object(vortex), "age", 2, None);
    let hand = t.hand_size(P0);
    t.answer_yes(P0, true);
    t.advance_to(P0, Step::Upkeep);
    t.resolve_all();
    assert!(t.on_battlefield(vortex));
    assert_eq!(t.hand_size(P0), hand + 3);
}

#[test]
fn awaken_the_blood_avatar_is_listed_when_sacrifices_make_it_affordable() {
    // The back face of Extus, {6}{B}{R}: "you may sacrifice any number of creatures. This
    // spell costs {2} less to cast for each creature sacrificed this way."
    cr!("118.3", "601.2b", "601.2f", "712.8b");
    ruling!(
        "Extus, Oriq Overlord",
        "Awaken the Blood Avatar’s first ability can’t reduce its cost below {B}{R}."
    );
    interp!("castability-is-optimistic");
    supported("Extus, Oriq Overlord");
    // (Badlands, creatures, whether it can be cast.)
    for (lands, creatures, castable) in [(2, 3, true), (2, 2, false), (4, 2, true), (1, 4, false)] {
        let mut t = TestGame::new(2);
        t.lands(P0, "Badlands", lands);
        for _ in 0..creatures {
            t.battlefield(P0, "Memnite");
        }
        let extus = t.hand(P0, "Extus, Oriq Overlord");
        let back = CastMethod::Half(1);
        assert_eq!(
            listed(&mut t, extus, back.clone()),
            castable,
            "{lands} lands, {creatures} creatures"
        );
        let sacrificed = creatures as i64;
        t.answer(P0, DecisionKind::OptionalCost, Answer::Number(sacrificed));
        let cast = t.cast(P0, extus).method(back).try_go();
        assert_eq!(cast.is_ok(), castable, "{lands} lands, {creatures}");
        if castable {
            assert!(t.named_on_battlefield("Memnite").is_empty());
        }
    }
}

#[test]
fn only_objects_that_can_pay_a_repeatable_cost_make_a_spell_affordable() {
    // "You may sacrifice any number of creatures" / "tap any number of untapped creatures
    // you control": creature cards elsewhere, tapped creatures, and creatures that can't be
    // sacrificed to cast a spell (Yasharn, Implacable Earth) don't make the spell cheaper.
    cr!("118.3", "601.2b", "601.2f", "701.21a");
    interp!("castability-is-optimistic");
    // What each needs for its cheapest cast with four creatures: {B}{B}, {R}, {4}{R}{R}.
    let spells = [
        ("Torgaar, Famine Incarnate", "Swamp", 2),
        ("Dargo, the Shipwrecker", "Mountain", 1),
        ("Explosive Singularity", "Mountain", 6),
    ];
    for (name, land, lands) in spells {
        supported(name);
        let start = |creatures: &dyn Fn(&mut TestGame)| {
            let mut t = TestGame::new(2);
            t.lands(P0, land, lands);
            let spell = t.hand(P0, name);
            creatures(&mut t);
            listed(&mut t, spell, CastMethod::Normal)
        };
        let four = |place: &dyn Fn(&mut TestGame) -> ObjectId| {
            start(&|t| {
                for _ in 0..4 {
                    place(t);
                }
            })
        };
        assert!(four(&|t| t.battlefield(P0, "Grizzly Bears")), "{name}");
        assert!(!four(&|t| t.battlefield(P1, "Grizzly Bears")), "{name}");
        assert!(!four(&|t| t.graveyard(P0, "Grizzly Bears")), "{name}");
        assert!(!four(&|t| t.exile(P0, "Grizzly Bears")), "{name}");
        assert!(!four(&|t| t.hand(P0, "Grizzly Bears")), "{name}");
        // Tapped creatures can be sacrificed, not tapped.
        let tapped = four(&|t| {
            let bears = t.battlefield(P0, "Grizzly Bears");
            t.g.objects[bears.0 as usize].tapped = true;
            bears
        });
        assert_eq!(tapped, name != "Explosive Singularity", "{name}");
        // "Players can't pay life or sacrifice nonland permanents to cast spells or
        // activate abilities."
        let yasharn = start(&|t| {
            t.battlefield(P1, "Yasharn, Implacable Earth");
            for _ in 0..4 {
                t.battlefield(P0, "Grizzly Bears");
            }
        });
        assert_eq!(yasharn, name == "Explosive Singularity", "{name}");
    }
}

#[test]
fn a_creature_tapped_for_mana_isnt_tapped_to_make_explosive_singularity_cheaper() {
    // {8}{R}{R}, {1} less for each creature tapped: four Mountains and four Llanowar Elves
    // pay for eight mana's worth of it at most, however they're split.
    cr!("601.2f", "601.2g", "601.2h");
    interp!("castability-is-optimistic");
    for (mountains, castable) in [(4, false), (6, true)] {
        let mut t = TestGame::new(2);
        t.lands(P0, "Mountain", mountains);
        for _ in 0..4 {
            t.battlefield(P0, "Llanowar Elves");
        }
        let spell = t.hand(P0, "Explosive Singularity");
        assert_eq!(listed(&mut t, spell, CastMethod::Normal), castable);
    }
}

#[test]
fn a_counter_pays_only_one_of_two_costs_that_remove_counters() {
    // Hierophant Bio-Titan, {10}{G}{G}: "you may remove any number of +1/+1 counters from
    // among creatures you control. This spell costs {2} less to cast for each counter
    // removed this way." Cast "by removing a counter from a creature you control in
    // addition to paying their other costs" (Falco Spara, Pactweaver).
    cr!("118.3", "118.8", "601.2b", "601.2h");
    ruling!(
        "Falco Spara, Pactweaver",
        "Removing a counter from a creature is an additional cost of casting the spell and may be combined with other additional costs"
    );
    supported("Hierophant Bio-Titan");
    supported("Falco Spara, Pactweaver");
    // (Lands, +1/+1 counters, shield counters, the most +1/+1 counters offered.)
    for (lands, counters, shields, most) in [
        (8, 2, 0, None),
        (10, 2, 0, Some(1)),
        (8, 3, 0, Some(2)),
        (8, 2, 1, Some(2)),
        (12, 1, 0, Some(0)),
        (12, 0, 0, None),
    ] {
        let case = format!("{lands} lands, {counters} and {shields} counters");
        let mut t = TestGame::new(2);
        t.lands(P0, "Forest", lands);
        t.battlefield(P0, "Falco Spara, Pactweaver");
        let falco = t.named_on_battlefield("Falco Spara, Pactweaver")[0];
        t.g.objects[falco.0 as usize].counters.clear();
        let bears = t.battlefield(P0, "Grizzly Bears");
        // The shield counter comes first among the bears' counters, and "a counter" isn't
        // taken from the ones the other cost needs.
        if shields > 0 {
            t.g.add_counters(Entity::Object(bears), "shield", shields, None);
        }
        if counters > 0 {
            t.g.add_counters(Entity::Object(bears), "+1/+1", counters, None);
        }
        let titan = t.library_top(P0, "Hierophant Bio-Titan");
        assert_eq!(
            listed(&mut t, titan, CastMethod::Normal),
            most.is_some(),
            "{case}"
        );
        let Some(most) = most else { continue };
        t.answer(P0, DecisionKind::OptionalCost, Answer::Number(most));
        let spell = t.cast(P0, titan).go();
        let offered = if most > 0 {
            vec![Some(most as u32)]
        } else {
            vec![]
        };
        assert_eq!(most_offered(&t), offered, "{case}");
        let left = counters + shields - most as u32 - 1;
        assert_eq!(
            t.counters(bears, "+1/+1") + t.counters(bears, "shield"),
            left,
            "{case}"
        );
        assert_eq!(t.zone(spell), Zone::Stack);
    }
}

#[test]
fn dawnhand_dissidents_three_counters_arent_also_removed_for_the_bio_titan() {
    // "During your turn, you may cast creature spells from among cards you own exiled with
    // this creature by removing three counters from among creatures you control in addition
    // to paying their other costs."
    cr!("118.3", "118.8", "601.2b", "601.2h");
    ruling!(
        "Dawnhand Dissident",
        "You must still pay all costs and follow any timing restrictions and permissions for creature spells you cast from exile this way."
    );
    supported("Dawnhand Dissident");
    for (counters, most) in [(4, None), (5, Some(2)), (6, Some(3))] {
        let mut t = TestGame::new(2);
        let dissident = t.battlefield(P0, "Dawnhand Dissident");
        let titan = t.graveyard(P0, "Hierophant Bio-Titan");
        // "{T}, Blight 2: Exile target card from a graveyard."
        let bears = t.battlefield(P0, "Hill Giant");
        t.answer_choose(P0, &[Entity::Object(bears)]);
        t.activate(P0, dissident, 1, &[Entity::Object(titan)])
            .unwrap();
        t.resolve_all();
        let titan = t.g.current(titan);
        assert_eq!(t.zone(titan), Zone::Exile);
        t.g.objects[bears.0 as usize].counters.clear();
        t.g.add_counters(Entity::Object(bears), "+1/+1", counters, None);
        t.lands(P0, "Forest", 8);
        assert_eq!(
            listed(&mut t, titan, CastMethod::Normal),
            most.is_some(),
            "{counters} counters"
        );
        let Some(most) = most else { continue };
        t.answer(P0, DecisionKind::OptionalCost, Answer::Number(most));
        t.cast(P0, titan).go();
        assert_eq!(most_offered(&t), vec![Some(most as u32)]);
        assert_eq!(t.counters(bears, "+1/+1"), counters - most as u32 - 3);
    }
}
