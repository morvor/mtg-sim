//! Hidden information: what a player's observation, requests and event feed show.

mod common;

use mtg_api::events::describe_events;
use mtg_api::request::{prepare, PresentOptions};
use mtg_api::view::observe;
use mtg_engine::decision::Decision;
use mtg_engine::testing::*;
use mtg_engine::*;

fn json<T: serde::Serialize>(v: &T) -> String {
    serde_json::to_string(v).unwrap()
}

/// A game where P1 has secrets: cards in hand, a known library order, a face-down
/// creature and a face-down exiled card.
fn secrets() -> (TestGame, ObjectId, ObjectId) {
    let mut t = TestGame::new(2);
    t.g.event_feed.enable();
    t.hand(P1, "Counterspell");
    t.hand(P1, "Brainstorm");
    t.library_top(P1, "Ancestral Recall");
    t.library_top(P0, "Time Walk");
    t.hand(P0, "Lightning Bolt");
    let akroma = t.battlefield(P1, "Akroma, Angel of Fury");
    assert!(mtg_engine::facedown::turn_face_down(&mut t.g, akroma));
    let exiled = t.exile(P1, "Mox Sapphire");
    t.g.objects[exiled.0 as usize].face_down = true;
    t.g.recompute();
    (t, akroma, exiled)
}

#[test]
fn opponents_hand_and_libraries_are_hidden() {
    cr!("400.2", "401.2", "402.3");
    interp!("hidden-information");
    let (t, _, _) = secrets();
    let p0 = json(&observe(&t.g, Some(P0)));
    // The opponent's hand: only its size (CR 402.3).
    assert!(!p0.contains("Counterspell"), "{p0}");
    assert!(!p0.contains("Brainstorm"));
    // Libraries: neither player may look at them (CR 401.2), not even their own.
    assert!(!p0.contains("Ancestral Recall"));
    assert!(!p0.contains("Time Walk"));
    // The viewer's own hand is visible.
    assert!(p0.contains("Lightning Bolt"));
    let o = observe(&t.g, Some(P0));
    assert_eq!(o.players[1].hand_count, 2);
    assert!(o.players[1].hand.is_empty());
    assert_eq!(o.players[0].hand.len(), 1);
    assert!(o.players[1].library_known.is_empty());
    assert_eq!(
        o.players[1].library_count,
        t.g.player(P1).library.len() as u32
    );
    // P1 sees their own hand but not P0's.
    let p1 = json(&observe(&t.g, Some(P1)));
    assert!(p1.contains("Counterspell") && p1.contains("Brainstorm"));
    assert!(!p1.contains("Lightning Bolt"));
    // The omniscient view shows everything, libraries in order.
    let all = observe(&t.g, None);
    let all_json = json(&all);
    for name in [
        "Counterspell",
        "Brainstorm",
        "Ancestral Recall",
        "Time Walk",
        "Lightning Bolt",
        "Akroma, Angel of Fury",
        "Mox Sapphire",
    ] {
        assert!(all_json.contains(name), "omniscient view lacks {name}");
    }
    let top = &all.players[1].library_known[0];
    assert_eq!(top.0, 0);
    assert_eq!(top.1.card.name.as_deref(), Some("Ancestral Recall"));
}

#[test]
fn face_down_permanents_are_seen_only_by_their_controller() {
    cr!("708.5", "708.2");
    interp!("hidden-information");
    let (t, akroma, _) = secrets();
    let p0 = observe(&t.g, Some(P0));
    let p0_json = json(&p0);
    assert!(!p0_json.contains("Akroma"), "{p0_json}");
    let fd = p0.battlefield.iter().find(|o| o.id == akroma.0).unwrap();
    assert!(fd.face_down);
    assert_eq!(fd.card.name, None);
    assert_eq!((fd.card.power, fd.card.toughness), (Some(2), Some(2)));
    assert!(fd.face_down_card.is_none());
    // Its controller may look at it (CR 708.5).
    let p1 = observe(&t.g, Some(P1));
    let mine = p1.battlefield.iter().find(|o| o.id == akroma.0).unwrap();
    assert_eq!(
        mine.face_down_card.as_ref().and_then(|c| c.name.as_deref()),
        Some("Akroma, Angel of Fury")
    );
}

#[test]
fn face_down_exiled_cards_are_hidden_until_a_player_may_look() {
    cr!("406.3");
    let (mut t, _, exiled) = secrets();
    let p0 = json(&observe(&t.g, Some(P0)));
    assert!(!p0.contains("Mox Sapphire"));
    // Still listed (its existence is public), without its identity.
    let o = observe(&t.g, Some(P0));
    let card = o.players[1]
        .exile
        .iter()
        .find(|c| c.id == exiled.0)
        .unwrap();
    assert!(card.card.name.is_none() && card.face_down);
    mtg_engine::zones::allow_look(&mut t.g, P0, exiled);
    let p0 = json(&observe(&t.g, Some(P0)));
    assert!(p0.contains("Mox Sapphire"));
}

#[test]
fn requests_and_events_dont_leak_hidden_cards() {
    cr!("402.3", "708.5");
    interp!("hidden-information");
    let (mut t, _, _) = secrets();
    let before = t.g.event_feed.len();
    t.g.draw_cards(P1, 1);
    t.g.flush_events();
    let drawn_name = "Ancestral Recall";
    assert!(
        t.g.find_in_zone(mtg_engine::object::Zone::Hand(P1), drawn_name)
            .len()
            == 1
    );
    let events = t.g.event_feed.since(before);
    let for_p0 = json(&describe_events(&t.g, Some(P0), &events));
    assert!(for_p0.contains("P1 drew a card"), "{for_p0}");
    assert!(!for_p0.contains(drawn_name));
    let for_p1 = json(&describe_events(&t.g, Some(P1), &events));
    assert!(for_p1.contains(drawn_name), "{for_p1}");
    // A priority request for P0 names nothing P0 can't see.
    let actions = t.g.legal_actions(P0);
    let req = prepare(
        &t.g,
        P0,
        P0,
        &Decision::Priority { actions },
        1,
        &PresentOptions::default(),
    );
    let s = json(&req.request);
    for hidden in [
        "Counterspell",
        "Brainstorm",
        drawn_name,
        "Akroma",
        "Mox Sapphire",
        "Time Walk",
    ] {
        assert!(!s.contains(hidden), "request leaks {hidden}");
    }
}

#[test]
fn a_controlled_players_view_is_shared_with_its_controller() {
    cr!("724.4");
    let (mut t, _, _) = secrets();
    // P0 controls P1's turn (Mindslaver).
    let ts = t.g.new_timestamp();
    t.g.player_control
        .active
        .push(mtg_engine::player_control::ControlEffect {
            controller: P0,
            player: P1,
            span: mtg_engine::player_control::ControlSpan::NextTurn,
            timestamp: ts,
            extra_turn_after: false,
        });
    let p0 = json(&observe(&t.g, Some(P0)));
    assert!(p0.contains("Counterspell"), "{p0}");
}

#[test]
fn a_controlled_players_secret_choice_is_shown_to_the_player_controlling_them() {
    cr!("724.4");
    interp!("hidden-information");
    // P1's Stalking Leonin: "When this creature enters, secretly choose an opponent."
    let mut t = TestGame::new(3);
    t.answer_choose(P1, &[Entity::Player(P2)]);
    let leonin = t.enter(P1, "Stalking Leonin");
    t.resolve_all();
    let seen = |t: &TestGame| {
        [P0, P1, P2].map(|v| {
            let mut all = observe(&t.g, Some(v)).battlefield.into_iter();
            all.find(|o| o.id == leonin.0).unwrap().choices
        })
    };
    let (secret, shown) = (["P1 chose secretly"], ["P1 chose P2"]);
    assert_eq!(seen(&t), [secret, shown, secret]);
    // P0 controls P1's turn (Mindslaver).
    let ts = t.g.new_timestamp();
    t.g.player_control
        .active
        .push(mtg_engine::player_control::ControlEffect {
            controller: P0,
            player: P1,
            span: mtg_engine::player_control::ControlSpan::NextTurn,
            timestamp: ts,
            extra_turn_after: false,
        });
    assert_eq!(seen(&t), [shown, shown, secret]);
}

#[test]
fn events_dont_link_a_hidden_draw_to_where_the_card_went() {
    cr!("402.3");
    let (mut t, _, _) = secrets();
    let before = t.g.event_feed.len();
    let drawn = t.g.draw_cards(P1, 1)[0];
    t.g.flush_events();
    // The drawn card then becomes public (here: it's exiled face up).
    let now =
        t.g.move_object(
            drawn,
            mtg_engine::object::Zone::Exile,
            mtg_engine::events::MoveCause::Exile,
            Some(P1),
        )
        .unwrap();
    t.g.flush_events();
    let events = t.g.event_feed.since(before);
    let for_p0 = describe_events(&t.g, Some(P0), &events);
    let draw = for_p0.iter().find(|e| e.kind == "draw").unwrap();
    // P0 didn't see which card was drawn: the draw event mustn't point at the exiled card
    // it became.
    assert!(!draw.objects.contains(&now.0), "{draw:?}");
    // Nor that it has been used since.
    assert_eq!(draw.text, "P1 drew a card");
    // P1 saw it.
    let for_p1 = describe_events(&t.g, Some(P1), &events);
    let draw = for_p1.iter().find(|e| e.kind == "draw").unwrap();
    assert!(draw.objects.contains(&now.0), "{draw:?}");
}

#[test]
fn every_player_sees_a_face_down_permanents_public_characteristics() {
    cr!("708.2", "708.2a", "613.2b");
    // Cyber Conversion turns P1's Hill Giant face down: "It's a 2/2 Cyberman artifact
    // creature." Every player sees a nameless 2/2 Cyberman artifact creature with its
    // +1/+1 counter, and keeps tracking it by the same id; only P1 sees the Giant.
    let mut t = TestGame::new(2);
    let giant = t.battlefield(P1, "Hill Giant");
    t.g.add_counters(
        Entity::Object(giant),
        mtg_engine::types::counters::PLUS1,
        1,
        None,
    );
    t.answer_targets(P0, &[Entity::Object(giant)]);
    t.lands(P0, "Island", 3);
    let spell = t.hand(P0, "Cyber Conversion");
    t.cast(P0, spell).go();
    t.resolve_all();
    assert_eq!(t.g.current(giant), giant);
    for viewer in [P0, P1] {
        let obs = observe(&t.g, Some(viewer));
        let fd = obs.battlefield.iter().find(|o| o.id == giant.0).unwrap();
        assert!(fd.face_down);
        assert_eq!(fd.card.name, None);
        assert_eq!((fd.card.power, fd.card.toughness), (Some(3), Some(3)));
        let j = json(&fd.card);
        assert!(
            j.contains("Cyberman") && j.contains("artifact"),
            "{viewer:?}: {j}"
        );
        assert!(!j.contains("Giant"), "{viewer:?}: {j}");
    }
    let p0 = json(&observe(&t.g, Some(P0)));
    assert!(!p0.contains("Hill Giant"), "{p0}");
}

#[test]
fn a_secret_choice_is_shown_only_to_its_chooser_until_revealed() {
    cr!("607.2d");
    let mut t = TestGame::new(3);
    t.set_step(P0, mtg_engine::turn::Step::PrecombatMain);
    t.answer_choose(P0, &[Entity::Player(P2)]);
    let archon = t.enter(P0, "Guardian Archon");
    t.settle();
    let view = |t: &TestGame, v: PlayerId| {
        observe(&t.g, Some(v))
            .battlefield
            .into_iter()
            .find(|o| o.id == archon.0)
            .unwrap()
            .choices
    };
    // P0 made the choice and sees it; the others see only that a choice was made.
    assert_eq!(view(&t, P0), vec!["P0 chose P2".to_string()]);
    assert_eq!(view(&t, P1), vec!["P0 chose secretly".to_string()]);
    assert_eq!(view(&t, P2), vec!["P0 chose secretly".to_string()]);
    let p1 = json(&observe(&t.g, Some(P1)));
    assert!(!p1.contains("chose P2"), "{p1}");
    // Revealing it (the cost of its ability) shows it to everyone.
    t.activate(P0, archon, 0, &[Entity::Object(archon)])
        .unwrap();
    assert_eq!(view(&t, P1), vec!["P0 chose P2".to_string()]);
}

/// An agent that records what its player observes when asked to choose a number.
struct Peeker(std::sync::Arc<std::sync::Mutex<Vec<String>>>);

impl mtg_engine::decision::Agent for Peeker {
    fn decide(
        &mut self,
        game: &mtg_engine::game::Game,
        player: PlayerId,
        decision: &Decision,
    ) -> mtg_engine::decision::Answer {
        if matches!(decision, Decision::ChooseNumber { .. }) {
            self.0
                .lock()
                .unwrap()
                .push(serde_json::to_string(&observe(game, Some(player))).unwrap());
            return mtg_engine::decision::Answer::Number(3);
        }
        mtg_engine::decision::Answer::Default
    }
}

#[test]
fn a_later_player_choosing_secretly_doesnt_see_the_earlier_secret_choices() {
    cr!("101.4");
    let mut t = TestGame::new(2);
    t.set_step(P0, mtg_engine::turn::Step::PrecombatMain);
    let seen = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    t.g.set_agent(P1, Box::new(Peeker(seen.clone())));
    t.answer(
        P0,
        DecisionKind::Number,
        mtg_engine::decision::Answer::Number(42),
    );
    let ogre = t.enter(P0, "Menacing Ogre");
    t.resolve_all();
    let seen = seen.lock().unwrap();
    assert_eq!(seen.len(), 1, "P1 chose a number");
    // "Each player secretly chooses a number": P0 chose first, but P1 doesn't see it.
    assert!(!seen[0].contains("chose 42"), "{}", seen[0]);
    assert!(seen[0].contains("P0 chose secretly"), "{}", seen[0]);
    // Once revealed, everyone sees both numbers.
    let after = json(&observe(&t.g, Some(P1)));
    assert!(
        after.contains("P0 chose 42") && after.contains("P1 chose 3"),
        "{after}"
    );
    assert_eq!(
        (t.life(P0), t.life(P1)),
        (20 - 42, 20),
        "the highest number"
    );
    let _ = ogre;
}

#[test]
fn an_open_choice_is_shown_to_every_player() {
    cr!("607.2d");
    let mut t = TestGame::new(2);
    t.set_step(P0, mtg_engine::turn::Step::PrecombatMain);
    t.answer(
        P0,
        DecisionKind::Option,
        mtg_engine::decision::Answer::Index(0),
    );
    t.answer(
        P1,
        DecisionKind::Option,
        mtg_engine::decision::Answer::Index(1),
    );
    let angel = t.enter(P0, "Archangel of Strife");
    t.settle();
    let o = observe(&t.g, Some(P1));
    let a = o.battlefield.iter().find(|o| o.id == angel.0).unwrap();
    assert_eq!(a.choices, vec!["P0 chose war", "P1 chose peace"]);
}

#[test]
fn a_choice_of_two_things_is_shown_whole() {
    cr!("607.2d");
    // "As Greymond enters, choose two abilities from among first strike, vigilance, and
    // lifelink. Humans you control have each of the chosen abilities."
    let entered = |name: &str, picks: [usize; 2]| {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Forest");
        for i in picks {
            let pick = mtg_engine::decision::Answer::Index(i);
            t.answer(P0, DecisionKind::Option, pick);
        }
        let id = t.enter(P0, name);
        t.settle();
        let seen = observe(&t.g, Some(P1)).battlefield;
        let of = |id: u32| seen.iter().find(|o| o.id == id).unwrap().clone();
        (of(id.0), seen[0].card.subtypes.clone())
    };
    let (greymond, _) = entered("Greymond, Avacyn's Stalwart", [1, 0]);
    assert_eq!(greymond.choices, ["P0 chose vigilance, first strike"]);
    assert_eq!(greymond.card.keywords, ["Vigilance", "First Strike"]);
    // "As this enchantment enters, choose two basic land types. Basic lands of the first
    // chosen type are the second chosen type."
    let (terrain, land) = entered("Illusionary Terrain", [4, 1]);
    assert_eq!(terrain.choices, ["P0 chose Forest, Island"]);
    assert_eq!(land, ["Island"]);
}

#[test]
fn every_name_that_counts_as_the_chosen_name_is_shown() {
    cr!("607.2d");
    interp!("the-chosen-name-is-any-name-chosen");
    // Yarok makes Petrified Hamlet's "When this land enters, choose a land card name" trigger
    // twice, and its other abilities refer to both names.
    for (second, shown) in [
        ("Mishra's Factory", "Mutavault, Mishra's Factory"),
        ("Mutavault", "Mutavault"),
    ] {
        let mut t = TestGame::new(2);
        t.set_step(P0, mtg_engine::turn::Step::PrecombatMain);
        t.battlefield(P0, "Yarok, the Desecrated");
        for name in ["Mutavault", second] {
            t.answer(
                P0,
                DecisionKind::Name,
                mtg_engine::decision::Answer::Text(name.into()),
            );
        }
        let hamlet = t.enter(P0, "Petrified Hamlet");
        t.resolve_all();
        let o = observe(&t.g, Some(P1));
        let h = o.battlefield.iter().find(|o| o.id == hamlet.0).unwrap();
        assert_eq!(h.choices, vec![format!("P0 chose {shown}")]);
    }
}

#[test]
fn a_name_that_no_longer_counts_isnt_shown() {
    cr!("607.2d");
    interp!("the-chosen-name-is-any-name-chosen");
    // Conundrum Sphinx: "Whenever this creature attacks, each player chooses a card name. ...
    // If the card a player revealed has the name they chose, that player puts it into their
    // hand." One ability both has a name chosen and refers to it, so of the names chosen as it
    // attacks twice only the second time's count then.
    let mut t = TestGame::new(2);
    let sphinx = t.battlefield(P0, "Conundrum Sphinx");
    for (names, taken) in [(["Shock", "Forest"], 1), (["Gray Ogre", "Swamp"], 0)] {
        t.advance_to(P0, mtg_engine::turn::Step::BeginningOfCombat);
        for (p, name) in [P0, P1].into_iter().zip(names) {
            t.library_top(p, "Shock");
            t.answer(
                p,
                DecisionKind::Name,
                mtg_engine::decision::Answer::Text(name.into()),
            );
        }
        let hand = t.g.player(P0).hand.len();
        t.answer(
            P0,
            DecisionKind::Attackers,
            mtg_engine::decision::Answer::Attackers(vec![(sphinx, Entity::Player(P1))]),
        );
        t.advance_to(P0, mtg_engine::turn::Step::DeclareAttackers);
        t.resolve_all();
        assert_eq!(t.g.player(P0).hand.len(), hand + taken, "{names:?}");
        let o = observe(&t.g, Some(P1));
        let s = o.battlefield.iter().find(|o| o.id == sphinx.0).unwrap();
        let chose = [P0, P1].iter().zip(names);
        let shown: Vec<String> = chose.map(|(p, n)| format!("{p} chose {n}")).collect();
        assert_eq!(s.choices, shown);
        t.advance_to(P1, mtg_engine::turn::Step::PrecombatMain);
    }
}

#[test]
fn every_players_mana_pool_is_public() {
    cr!("106.4");
    interp!("hidden-information");
    // Announcing mana in pools (CR 106.4a, 106.4b) is a communication procedure; the
    // engine keeps every pool public instead.
    let mut t = TestGame::new(2);
    t.g.add_mana(
        P1,
        vec![mtg_engine::mana::Mana::new(mtg_engine::mana::ManaType::R)],
        None,
    );
    let obs = observe(&t.g, Some(P0));
    assert_eq!(obs.players[1].mana_pool.get("R"), Some(&1));
}

#[test]
fn other_players_dont_see_the_order_of_cards_put_on_the_bottom() {
    cr!("401.2", "701.20a");
    ruling!(
        "Sages of the Anima",
        "Other players don’t get to see the order that you put the cards on the bottom of your library."
    );
    // Sages of the Anima: "If you would draw a card, instead reveal the top three cards of
    // your library. Put all creature cards revealed this way into your hand and the rest
    // on the bottom of your library in any order."
    let mut t = TestGame::new(2);
    t.g.event_feed.enable();
    t.battlefield(P0, "Sages of the Anima");
    t.g.players[0].library.clear();
    for name in ["Wastes", "Forest", "Plains", "Swamp", "Island"] {
        t.library_top(P0, name);
    }
    let before = t.g.event_feed.len();
    let asked = t.asked().len();
    t.g.draw_cards(P0, 1);
    t.g.flush_events();
    t.settle();
    // Island, Swamp and Plains were revealed (everyone saw them) and put on the bottom in
    // an order P0 chose.
    let order: Vec<_> = t.asked()[asked..]
        .iter()
        .filter(|(_, d)| matches!(d, Decision::Order { .. }))
        .map(|(p, _)| *p)
        .collect();
    assert_eq!(order, vec![P0]);
    let all = observe(&t.g, None);
    let bottom: Vec<_> = all.players[0].library_known[2..]
        .iter()
        .map(|(_, v)| v.card.name.clone().unwrap_or_default())
        .collect();
    let mut sorted = bottom.clone();
    sorted.sort();
    assert_eq!(sorted, vec!["Island", "Plains", "Swamp"]);
    // P1's observation shows no card of that library, and the event feed doesn't tell P1
    // where in it each revealed card went.
    let p1 = observe(&t.g, Some(P1));
    assert_eq!(p1.players[0].library_count, 5);
    assert!(
        p1.players[0].library_known.is_empty(),
        "{:?}",
        p1.players[0].library_known
    );
    let events = t.g.event_feed.since(before);
    for e in describe_events(&t.g, Some(P1), &events) {
        assert!(
            !e.text.contains("bottom") || !bottom.iter().any(|n| e.text.contains(n.as_str())),
            "{e:?}"
        );
    }
}

/// The names a player reads in the last "mill" event since `from`, and the ids it gives.
fn milled(t: &TestGame, viewer: PlayerId, from: usize) -> (String, Vec<u32>) {
    let events = t.g.event_feed.since(from);
    let v = describe_events(&t.g, Some(viewer), &events);
    let e = v.iter().rfind(|e| e.kind == "mill").expect("a mill event");
    (e.text.clone(), e.objects.clone())
}

/// A card milled and shuffled back was revealed: the event names it, but doesn't say which
/// card of the library it is now.
#[test]
fn a_milled_card_shuffled_back_is_named_as_it_was_revealed() {
    cr!("701.17a", "701.20a");
    for back in ["Darksteel Colossus", "Progenitus"] {
        let mut t = TestGame::new(2);
        t.g.event_feed.enable();
        t.library_top(P1, "Forest");
        t.library_top(P1, back);
        let before = t.g.event_feed.len();
        t.g.mill(P1, 2);
        t.g.flush_events();
        for viewer in [P0, P1] {
            let (text, objects) = milled(&t, viewer, before);
            assert!(text.contains(back) && text.contains("Forest"), "{text}");
            assert!(!text.contains("hidden"), "{text}");
            assert_eq!(objects.len(), 1, "the Forest's");
        }
    }
}

/// So is one that left the graveyard for a hidden zone before the player reads about it.
#[test]
fn a_milled_card_returned_to_the_hand_since_is_named_as_it_was_milled() {
    cr!("701.17a", "404.2");
    let mut t = TestGame::new(2);
    t.g.event_feed.enable();
    let bears = t.library_top(P1, "Grizzly Bears");
    let before = t.g.event_feed.len();
    t.g.mill(P1, 1);
    let bears = t.g.current(bears);
    t.g.move_object(
        bears,
        mtg_engine::object::Zone::Hand(P1),
        mtg_engine::events::MoveCause::Effect,
        Some(P1),
    );
    t.g.flush_events();
    let (text, objects) = milled(&t, P0, before);
    assert!(text.contains("Grizzly Bears"), "{text}");
    assert!(!text.contains("hidden"), "{text}");
    assert!(objects.is_empty(), "not which card of the hand it is");
}

/// P1's agent: when asked to choose objects, records how P0 and P1 each see the choices
/// made for the permanents (`ObjectView::choices`), then chooses the first candidate.
struct ChoiceSpy(std::sync::Arc<std::sync::Mutex<Vec<(PlayerId, Vec<String>)>>>);

impl mtg_engine::decision::Agent for ChoiceSpy {
    fn decide(
        &mut self,
        game: &mtg_engine::game::Game,
        _player: PlayerId,
        decision: &Decision,
    ) -> mtg_engine::decision::Answer {
        if let Decision::ChooseEntities { candidates, .. } = decision {
            let mut seen = self.0.lock().unwrap();
            for v in [P0, P1] {
                let choices = observe(game, Some(v))
                    .battlefield
                    .into_iter()
                    .flat_map(|o| o.choices)
                    .collect();
                seen.push((v, choices));
            }
            return mtg_engine::decision::Answer::Entities(vec![candidates[0]]);
        }
        mtg_engine::decision::Answer::Default
    }
}

#[test]
fn objects_chosen_secretly_are_hidden_from_the_other_player_until_revealed() {
    cr!("101.4", "608.2c");
    let mut t = TestGame::new(2);
    t.set_step(P0, mtg_engine::turn::Step::PrecombatMain);
    let bears = t.battlefield(P1, "Grizzly Bears");
    let giant = t.battlefield(P1, "Hill Giant");
    let seen = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    t.g.set_agent(P1, Box::new(ChoiceSpy(seen.clone())));
    // "you and target opponent each secretly choose a creature that player controls":
    // P0 chooses the Giant, then P1 (the spy) chooses.
    t.answer_targets(P0, &[Entity::Player(P1)]);
    t.answer_choose(P0, &[Entity::Object(giant)]);
    let malik = t.enter(P0, "Malik, Grim Manipulator");
    t.resolve_all();
    let seen = seen.lock().unwrap().clone();
    // While P1 chooses, P0 sees its own choice; P1 sees only that P0 chose.
    assert_eq!(
        seen,
        vec![
            (P0, vec![format!("P0 chose Hill Giant #{}", giant.0)]),
            (P1, vec!["P0 chose secretly".to_string()]),
        ]
    );
    // Then the choices are revealed: everyone sees both, and both creatures were
    // sacrificed.
    let picked = if t.on_battlefield(bears) {
        format!("Hill Giant #{}", giant.0)
    } else {
        format!("Grizzly Bears #{}", bears.0)
    };
    for v in [P0, P1] {
        let choices = observe(&t.g, Some(v))
            .battlefield
            .into_iter()
            .find(|o| o.id == malik.0)
            .unwrap()
            .choices;
        assert_eq!(
            choices,
            vec![
                format!("P0 chose Hill Giant #{}", giant.0),
                format!("P1 chose {picked}"),
            ]
        );
    }
    assert!(!t.on_battlefield(giant));
}

#[test]
fn stalking_leonins_chosen_opponent_is_secret_until_revealed_to_exile() {
    cr!("607.2d");
    ruling!(
        "Stalking Leonin",
        "There are several ways to secretly choose an opponent, including writing that player's name on a piece of paper that's kept with Stalking Leonin."
    );
    // P0's Stalking Leonin secretly chooses P2. Nobody else sees the choice until P0
    // reveals it to exile P2's attacker.
    let mut t = TestGame::new(3);
    t.answer_choose(P0, &[Entity::Player(P2)]);
    let leonin = t.enter(P0, "Stalking Leonin");
    t.resolve_all();
    let view = |t: &TestGame, v: PlayerId| {
        observe(&t.g, Some(v))
            .battlefield
            .into_iter()
            .find(|o| o.id == leonin.0)
            .unwrap()
            .choices
    };
    assert_eq!(view(&t, P0), vec!["P0 chose P2".to_string()]);
    for v in [P1, P2] {
        assert_eq!(view(&t, v), vec!["P0 chose secretly".to_string()], "{v:?}");
        let j = json(&observe(&t.g, Some(v)));
        assert!(!j.contains("chose P2"), "{v:?}: {j}");
    }
    // P2's Grizzly Bears attack P0; P0 reveals the choice and exiles them.
    let bears = t.battlefield(P2, "Grizzly Bears");
    t.set_step(P2, mtg_engine::turn::Step::BeginningOfCombat);
    t.answer(
        P2,
        DecisionKind::Attackers,
        mtg_engine::decision::Answer::Attackers(vec![(bears, Entity::Player(P0))]),
    );
    t.g.run_until(10_000, |g| {
        g.turn.step == mtg_engine::turn::Step::DeclareAttackers
            && g.turn.stage == mtg_engine::turn::Stage::Priority
    });
    t.settle();
    t.activate(P0, leonin, 0, &[Entity::Object(bears)]).unwrap();
    for v in [P1, P2] {
        assert_eq!(view(&t, v), vec!["P0 chose P2".to_string()], "{v:?}");
    }
    t.resolve_all();
    assert_eq!(t.zone(bears), mtg_engine::object::Zone::Exile);
}

#[test]
fn a_card_returned_at_random_from_a_graveyard_is_seen_by_everyone() {
    cr!("400.2", "701.20a");
    ruling!(
        "Charmbreaker Devils",
        "All players get to see which card you chose at random as it's returned to your hand."
    );
    let mut t = TestGame::new(2);
    t.g.event_feed.enable();
    t.battlefield(P0, "Charmbreaker Devils");
    t.graveyard(P0, "Opt");
    t.graveyard(P0, "Lightning Bolt");
    t.set_step(P0, mtg_engine::turn::Step::Untap);
    t.advance_to(P0, mtg_engine::turn::Step::Upkeep);
    let before = t.g.event_feed.len();
    t.resolve_all();
    t.g.flush_events();
    let returned = t.g.players[0].hand[0];
    let name = t.g.obj(returned).chars.name.to_string();
    assert!(name == "Opt" || name == "Lightning Bolt");
    // P1's event feed shows which card left the graveyard for the hand.
    let events = t.g.event_feed.since(before);
    let p1_events = describe_events(&t.g, Some(P1), &events);
    let seen = p1_events.iter().any(|e| {
        e.kind == "zone_change"
            && e.text.contains(name.as_str())
            && e.text.contains("graveyard to P0's hand")
    });
    assert!(seen, "P1 saw the returned card: {p1_events:?}");
    // And P1's observation of the graveyard no longer shows it.
    let p1 = observe(&t.g, Some(P1));
    assert!(!json(&p1.players[0].graveyard).contains(name.as_str()));
}

#[test]
fn the_card_revealed_from_among_the_cards_looked_at_is_shown_to_everyone() {
    cr!("701.20a", "401.2");
    ruling!(
        "Augur of Bolas",
        "You don't reveal the other two cards, nor do you reveal their order on the bottom of the library."
    );
    // Augur of Bolas: "look at the top three cards of your library. You may reveal an
    // instant or sorcery card from among them and put it into your hand."
    let mut t = TestGame::new(2);
    t.g.event_feed.enable();
    t.g.players[0].library.clear();
    for name in ["Forest", "Hill Giant", "Grizzly Bears", "Lightning Bolt"] {
        t.library_top(P0, name);
    }
    let before = t.g.event_feed.len();
    t.enter(P0, "Augur of Bolas");
    t.answer_yes(P0, true);
    let bolt =
        t.g.find_in_zone(mtg_engine::object::Zone::Library(P0), "Lightning Bolt")[0];
    t.answer_choose(P0, &[mtg_engine::types::Entity::Object(bolt)]);
    t.resolve_all();
    assert_eq!(
        t.g.find_in_zone(mtg_engine::object::Zone::Hand(P0), "Lightning Bolt")
            .len(),
        1
    );
    let events = t.g.event_feed.since(before);
    let for_p1 = json(&describe_events(&t.g, Some(P1), &events));
    assert!(for_p1.contains("revealed Lightning Bolt"), "{for_p1}");
    for hidden in ["Grizzly Bears", "Hill Giant"] {
        assert!(!for_p1.contains(hidden), "{hidden}: {for_p1}");
    }
}

#[test]
fn a_card_returned_from_a_graveyard_to_a_hand_is_seen_by_everyone() {
    cr!("400.2");
    ruling!(
        "Haunted Fengraf",
        "All players get to see which card you return to your hand."
    );
    // Haunted Fengraf: "{3}, {T}, Sacrifice this land: Return a creature card at random
    // from your graveyard to your hand."
    let mut t = TestGame::new(2);
    t.g.event_feed.enable();
    let fengraf = t.battlefield(P0, "Haunted Fengraf");
    t.lands(P0, "Wastes", 3);
    t.graveyard(P0, "Grizzly Bears");
    let before = t.g.event_feed.len();
    t.activate(P0, fengraf, 1, &[]).expect("Haunted Fengraf");
    t.resolve_all();
    assert!(t.in_hand(P0, "Grizzly Bears"));
    let events = t.g.event_feed.since(before);
    let for_p1 = json(&describe_events(&t.g, Some(P1), &events));
    assert!(
        for_p1.contains("Grizzly Bears") && for_p1.contains("hand"),
        "{for_p1}"
    );
}

#[test]
fn expert_level_safe_cards_stay_hidden_and_choices_secret_until_revealed() {
    cr!("406.3", "607.2d");
    ruling!(
        "Expert-Level Safe",
        "You don’t get to look at the cards exiled by Expert-Level Safe’s abilities."
    );
    ruling!(
        "Expert-Level Safe",
        "Keep those choices secret until they’re simultaneously revealed."
    );
    let mut t = TestGame::new(2);
    t.set_step(P0, mtg_engine::turn::Step::PrecombatMain);
    for _ in 0..3 {
        t.library_top(P0, "Mox Sapphire");
    }
    let safe = t.enter(P0, "Expert-Level Safe");
    t.resolve_all();
    let hidden = |t: &TestGame| {
        let o = observe(&t.g, Some(P0));
        let exiled: Vec<_> = o.players[0].exile.iter().collect();
        assert!(!exiled.is_empty());
        assert!(exiled.iter().all(|c| c.face_down && c.card.name.is_none()));
        exiled.len()
    };
    assert_eq!(hidden(&t), 2, "not even its controller sees them");
    assert!(!json(&observe(&t.g, Some(P0))).contains("Mox Sapphire"));
    // The choices: P1 doesn't see P0's number while choosing.
    let seen = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    t.g.set_agent(P1, Box::new(Peeker(seen.clone())));
    t.answer(
        P0,
        DecisionKind::Number,
        mtg_engine::decision::Answer::Number(2),
    );
    t.lands(P0, "Wastes", 1);
    t.activate(P0, safe, 0, &[Entity::Player(P1)]).unwrap();
    t.resolve_all();
    let seen = seen.lock().unwrap();
    assert_eq!(seen.len(), 1, "P1 chose a number");
    assert!(!seen[0].contains("chose 2"), "{}", seen[0]);
    let after = json(&observe(&t.g, Some(P1)));
    assert!(
        after.contains("P0 chose 2") && after.contains("P1 chose 3"),
        "{after}"
    );
    // No match (2 and 3): a third card exiled face down, still hidden.
    assert_eq!(hidden(&t), 3);
}

#[test]
fn a_card_returned_at_random_by_a_spell_is_seen_by_everyone() {
    cr!("400.2");
    ruling!(
        "Fossil Find",
        "All players get to see which card you chose at random."
    );
    ruling!(
        "Surreal Memoir",
        "All players get to see which card you chose at random."
    );
    for (spell, land) in [("Fossil Find", "Mountain"), ("Surreal Memoir", "Mountain")] {
        let mut t = TestGame::new(2);
        t.g.event_feed.enable();
        t.lands(P0, land, 1);
        t.lands(P0, "Wastes", 3);
        t.graveyard(P0, "Opt");
        t.graveyard(P0, "Lightning Bolt");
        let card = t.hand(P0, spell);
        let before = t.g.event_feed.len();
        t.cast(P0, card).go();
        t.resolve_all();
        t.g.flush_events();
        let returned = t.g.players[0].hand[0];
        let name = t.g.obj(returned).chars.name.to_string();
        assert!(name == "Opt" || name == "Lightning Bolt", "{spell}");
        let events = t.g.event_feed.since(before);
        let p1_events = describe_events(&t.g, Some(P1), &events);
        let seen = p1_events.iter().any(|e| {
            e.kind == "zone_change"
                && e.text.contains(name.as_str())
                && e.text.contains("graveyard to P0's hand")
        });
        assert!(seen, "{spell}: P1 saw the returned card: {p1_events:?}");
    }
}

/// An agent that records what its player sees of The Toymaker's Trap's choices when asked
/// to guess (an option among numbers), then guesses 1.
struct GuessSpy(std::sync::Arc<std::sync::Mutex<Vec<Vec<String>>>>, ObjectId);

impl mtg_engine::decision::Agent for GuessSpy {
    fn decide(
        &mut self,
        game: &mtg_engine::game::Game,
        player: PlayerId,
        decision: &Decision,
    ) -> mtg_engine::decision::Answer {
        if let Decision::ChooseOption { options, .. } = decision {
            if options.first().map(String::as_str) == Some("1") {
                let o = observe(game, Some(player));
                let trap = o.battlefield.iter().find(|v| v.id == self.1 .0).unwrap();
                self.0.lock().unwrap().push(trap.choices.clone());
                return mtg_engine::decision::Answer::Index(0);
            }
        }
        match decision {
            Decision::Priority { .. } => {
                mtg_engine::decision::Answer::Action(mtg_engine::decision::Action::Pass)
            }
            Decision::DeclareAttackers { .. } => mtg_engine::decision::Answer::Attackers(vec![]),
            Decision::DeclareBlockers { .. } => mtg_engine::decision::Answer::Blockers(vec![]),
            _ => mtg_engine::decision::Answer::Default,
        }
    }
}

#[test]
fn the_toymakers_trap_number_is_hidden_from_the_guesser_until_revealed() {
    cr!("608.2c");
    interp!("hidden-information");
    ruling!(
        "The Toymaker's Trap",
        "To secretly choose a number, write a number from 1 to 5 down without showing it to anyone else."
    );
    let mut t = TestGame::new(2);
    t.g.event_feed.enable();
    let trap = t.battlefield(P0, "The Toymaker's Trap");
    let seen = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    t.g.set_agent(P1, Box::new(GuessSpy(seen.clone(), trap)));
    // P0 chooses 3 (P1 guesses 1: wrong); next upkeep 5 among the four left.
    t.answer(
        P0,
        DecisionKind::Option,
        mtg_engine::decision::Answer::Index(2),
    );
    t.advance_to(P0, mtg_engine::turn::Step::Upkeep);
    t.resolve_all();
    let choices = |t: &TestGame, v: PlayerId| {
        observe(&t.g, Some(v))
            .battlefield
            .into_iter()
            .find(|o| o.id == trap.0)
            .unwrap()
            .choices
    };
    // Revealed after the guess (with the opponent P0 picked to guess).
    let shown = choices(&t, P1);
    assert!(
        shown.len() == 1 && shown[0].starts_with("P0 chose 3"),
        "{shown:?}"
    );
    assert_eq!(t.life(P1), 19);
    t.answer(
        P0,
        DecisionKind::Option,
        mtg_engine::decision::Answer::Index(3),
    );
    t.advance_to(P1, mtg_engine::turn::Step::Upkeep);
    t.advance_to(P0, mtg_engine::turn::Step::Upkeep);
    t.resolve_all();
    let shown = choices(&t, P1);
    assert!(
        shown.len() == 1 && shown[0].starts_with("P0 chose 5"),
        "{shown:?}"
    );
    // While guessing, P1 saw only that P0 had chosen, both times (not the number, nor the
    // earlier one).
    let seen = seen.lock().unwrap();
    assert_eq!(
        *seen,
        vec![
            vec!["P0 chose secretly".to_string()],
            vec!["P0 chose secretly".to_string()]
        ]
    );
    assert_eq!(t.life(P1), 18);
    // Each time everyone was told the number revealed: that one, whatever P0 has chosen for
    // the Trap since, and nothing else P0 chose for it (who guesses).
    let events = t.g.event_feed.since(0);
    let told: Vec<String> = describe_events(&t.g, Some(P1), &events)
        .into_iter()
        .map(|e| e.text)
        .filter(|text| text.contains("revealed their choice"))
        .collect();
    let trap = format!("The Toymaker's Trap #{}", trap.0);
    let numbers = [3, 5].map(|n| format!("P0 revealed their choice for {trap}: {n}"));
    assert_eq!(told, numbers);
}

#[test]
fn reap_the_pasts_random_cards_are_seen_by_everyone() {
    cr!("400.2");
    ruling!(
        "Reap the Past",
        "All players get to see which cards you chose at random as they’re returned to your hand."
    );
    // Reap the Past with X=1: one of Opt and Lightning Bolt returns at random.
    let mut t = TestGame::new(2);
    t.g.event_feed.enable();
    t.graveyard(P0, "Opt");
    t.graveyard(P0, "Lightning Bolt");
    t.lands(P0, "Mountain", 2);
    t.lands(P0, "Forest", 1);
    let reap = t.hand(P0, "Reap the Past");
    t.cast(P0, reap).x(1).go();
    let before = t.g.event_feed.len();
    t.resolve_all();
    t.g.flush_events();
    let hand = &t.g.players[0].hand;
    assert_eq!(hand.len(), 1);
    let name = t.g.obj(hand[0]).chars.name.to_string();
    let events = t.g.event_feed.since(before);
    let p1_events = describe_events(&t.g, Some(P1), &events);
    assert!(
        p1_events.iter().any(|e| e.kind == "zone_change"
            && e.text.contains(name.as_str())
            && e.text.contains("graveyard to P0's hand")),
        "P1 saw {name} returned: {p1_events:?}"
    );
}

#[test]
fn emissary_of_grudges_chosen_opponent_is_secret_until_revealed() {
    cr!("607.2d");
    ruling!(
        "Emissary of Grudges",
        "There are several ways to secretly choose an opponent, including writing that player’s name on a piece of paper that’s kept with Emissary of Grudges."
    );
    let mut t = TestGame::new(3);
    t.answer_choose(P0, &[Entity::Player(P2)]);
    let emissary = t.enter(P0, "Emissary of Grudges");
    t.settle();
    let view = |t: &TestGame, v: PlayerId| {
        observe(&t.g, Some(v))
            .battlefield
            .into_iter()
            .find(|o| o.id == emissary.0)
            .unwrap()
            .choices
    };
    assert_eq!(view(&t, P0), vec!["P0 chose P2".to_string()]);
    for v in [P1, P2] {
        assert_eq!(view(&t, v), vec!["P0 chose secretly".to_string()], "{v:?}");
        let j = json(&observe(&t.g, Some(v)));
        assert!(!j.contains("chose P2"), "{v:?}: {j}");
    }
    // Revealing it is the cost of its ability: P2's Lightning Bolt at P0 is redirected.
    t.lands(P2, "Mountain", 1);
    let bolt = t.hand(P2, "Lightning Bolt");
    let spell = t.cast(P2, bolt).target(P0).go();
    t.activate(P0, emissary, 0, &[Entity::Object(spell)])
        .unwrap();
    for v in [P1, P2] {
        assert_eq!(view(&t, v), vec!["P0 chose P2".to_string()], "{v:?}");
    }
}

#[test]
fn every_player_is_told_whether_a_card_goes_to_the_top_or_bottom_of_a_library() {
    cr!("401.2");
    ruling!(
        "Tolarian Contempt",
        "Every player gets to know whether a card is going to the top or bottom of any library."
    );
    ruling!(
        "Tolarian Contempt",
        "Each affected creature's owner chooses whether to put it on the top or bottom of their library."
    );
    // Tolarian Contempt: "At the beginning of your end step, for each opponent, choose up
    // to one target creature they control with a rejection counter on it. That creature's
    // owner puts it on their choice of the top or bottom of their library." P1 chooses the
    // bottom; P0 (and P2) are told.
    let mut t = TestGame::new(3);
    t.g.event_feed.enable();
    t.battlefield(P0, "Tolarian Contempt");
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.g.obj_mut(bears).counters.insert("rejection".into(), 1);
    t.library_top(P1, "Island");
    t.set_step(P0, mtg_engine::turn::Step::PostcombatMain);
    let before = t.g.event_feed.len();
    t.answer_targets(P0, &[Entity::Object(bears)]);
    t.answer(
        P1,
        mtg_engine::testing::DecisionKind::Option,
        mtg_engine::decision::Answer::Index(1),
    );
    t.advance_to(P0, mtg_engine::turn::Step::End);
    t.resolve_all();
    let lib = &t.g.players[P1.idx()].library;
    assert_eq!(
        t.g.obj(lib[0]).chars.name.as_str(),
        "Grizzly Bears",
        "on the bottom: {}",
        t.dump_log()
    );
    let events = t.g.event_feed.since(before);
    for viewer in [P0, P2] {
        let feed = json(&describe_events(&t.g, Some(viewer), &events));
        assert!(
            feed.contains("was put on the bottom of P1's library"),
            "{feed}"
        );
    }
    // Nobody, its owner included, is given the card's id in the library (CR 401.2: players
    // can't look at the cards in a library), which would let them follow it there.
    for viewer in [P0, P1, P2] {
        let views = describe_events(&t.g, Some(viewer), &events);
        let at: Vec<_> = views
            .iter()
            .filter(|e| e.kind == "library_position")
            .collect();
        assert_eq!(at.len(), 1, "{views:?}");
        assert!(at[0].objects.is_empty(), "{:?}", at[0]);
    }
}

#[test]
fn the_order_of_cards_put_into_the_same_library_position_at_once_is_hidden() {
    cr!("401.4");
    ruling!(
        "Tolarian Contempt",
        "However, if a player ends up putting multiple cards on top of their library or on the bottom of their library, either because a creature they owned but didn't control was rejected along with one they controlled or a rejected creature they owned was comprised of multiple cards (e.g. a mutated or melded permanent), other players don't get to know the relative order of those cards."
    );
    ruling!(
        "Tolarian Contempt",
        "Every player gets to know whether a card is going to the top or bottom of any library."
    );
    // P1 owns the Grizzly Bears it controls and the Hill Giant P2 controls, both rejected
    // to the bottom of P1's library, in the order P1 arranges them. The other players are
    // told which cards went to the bottom, the same way whatever the order (the events of
    // one simultaneous move used to come in the order the cards were put there).
    let mut feeds = Vec::new();
    let mut bottoms = Vec::new();
    for order in [vec![0, 1], vec![1, 0]] {
        let mut t = TestGame::new(3);
        t.g.event_feed.enable();
        t.battlefield(P0, "Tolarian Contempt");
        let bears = t.battlefield(P1, "Grizzly Bears");
        let giant = t.battlefield(P2, "Hill Giant");
        t.g.obj_mut(giant).owner = P1;
        for c in [bears, giant] {
            t.g.obj_mut(c).counters.insert("rejection".into(), 1);
        }
        t.g.dirty = true;
        t.set_step(P0, mtg_engine::turn::Step::PostcombatMain);
        t.answer_targets(P0, &[Entity::Object(bears)]);
        t.answer_targets(P0, &[Entity::Object(giant)]);
        for _ in 0..2 {
            t.answer(
                P1,
                DecisionKind::Option,
                mtg_engine::decision::Answer::Index(1),
            );
        }
        t.answer(
            P1,
            DecisionKind::Order,
            mtg_engine::decision::Answer::Indices(order),
        );
        let before = t.g.event_feed.len();
        t.advance_to(P0, mtg_engine::turn::Step::End);
        t.resolve_all();
        let lib = &t.g.players[P1.idx()].library;
        let bottom: Vec<String> = lib[..2]
            .iter()
            .map(|c| t.g.obj(*c).chars.name.to_string())
            .collect();
        bottoms.push(bottom);
        let events = t.g.event_feed.since(before);
        let feed: Vec<Vec<String>> = [P0, P2]
            .iter()
            .map(|v| {
                describe_events(&t.g, Some(*v), &events)
                    .into_iter()
                    .map(|e| e.text)
                    .filter(|x| x.contains("library"))
                    .collect()
            })
            .collect();
        for f in &feed {
            assert_eq!(
                f.iter()
                    .filter(|x| x.contains("was put on the bottom of P1's library"))
                    .count(),
                2,
                "{f:?}"
            );
        }
        feeds.push(feed);
    }
    assert_ne!(bottoms[0], bottoms[1], "P1 arranged them differently");
    assert_eq!(feeds[0], feeds[1]);
}

/// The texts of the "library_position" events `viewer` is told of, and the same with the
/// objects named.
fn positions(t: &TestGame, viewer: PlayerId, before: usize) -> Vec<String> {
    let views = describe_events(&t.g, Some(viewer), &t.g.event_feed.since(before));
    let at: Vec<_> = views
        .into_iter()
        .filter(|e| e.kind == "library_position")
        .collect();
    assert!(at.iter().all(|e| e.objects.is_empty()), "{at:?}");
    at.into_iter().map(|e| e.text).collect()
}

#[test]
fn every_player_is_told_where_cards_rearranged_in_a_library_go() {
    // Cards put in a position of the library they're already in don't change zones, but
    // every player sees how many go to the bottom and how many stay on top; not which
    // cards they are, nor in which order (CR 401.4).
    cr!("401.4", "701.22a", "401.7");
    let top = "a hidden card was put on the top of P0's library";
    let bottom = "a hidden card was put on the bottom of P0's library";
    let mut t = TestGame::new(2);
    t.g.event_feed.enable();
    // Opt: "Scry 1."
    let mut feeds = Vec::new();
    for keep in [true, false] {
        t.library_top(P0, "Forest");
        let card = t.library_top(P0, "Counterspell");
        let split = if keep {
            (vec![card], vec![])
        } else {
            (vec![], vec![card])
        };
        t.answer(
            P0,
            DecisionKind::Scry,
            mtg_engine::decision::Answer::Split(split.0, split.1),
        );
        let before = t.g.event_feed.len();
        mtg_engine::library::scry(&mut t.g, P0, 1);
        t.g.flush_events();
        for v in [P0, P1] {
            feeds.push(positions(&t, v, before));
        }
    }
    assert_eq!(feeds, [[top], [top], [bottom], [bottom]]);
    // Impulse: "Look at the top four cards of your library. Put one of them into your hand
    // and the rest on the bottom of your library in any order." Index: "Look at the top five
    // cards of your library, then put them back in any order." Whatever the order, the other
    // player is told the same.
    for (spell, orders, expected) in [
        ("Impulse", [vec![0, 1, 2], vec![2, 1, 0]], vec![bottom; 3]),
        (
            "Index",
            [vec![0, 1, 2, 3, 4], vec![4, 2, 0, 1, 3]],
            vec![top; 5],
        ),
    ] {
        let mut told = Vec::new();
        for order in orders {
            let mut t = TestGame::new(2);
            t.g.event_feed.enable();
            t.lands(P0, "Island", 2);
            let cards = ["Mox Jet", "Time Walk", "Ancestral Recall", "Mox Sapphire"];
            for c in cards.into_iter().chain(["Forest"]) {
                t.library_top(P0, c);
            }
            let spell = t.hand(P0, spell);
            t.cast(P0, spell).go();
            t.answer(
                P0,
                DecisionKind::Order,
                mtg_engine::decision::Answer::Indices(order),
            );
            let before = t.g.event_feed.len();
            t.resolve();
            assert_eq!(positions(&t, P1, before), expected);
            let all = json(&describe_events(
                &t.g,
                Some(P1),
                &t.g.event_feed.since(before),
            ));
            for c in cards {
                assert!(!all.contains(c), "{all}");
            }
            told.push(all);
        }
        assert_eq!(told[0], told[1]);
    }
    // "Nth from the top" of a library too small is its bottom (CR 401.7).
    let lib = t.g.player(P0).library.clone();
    let before = t.g.event_feed.len();
    mtg_engine::library::put_from_top(&mut t.g, P0, &lib[..1], 2);
    mtg_engine::library::put_from_top(&mut t.g, P0, &lib[..1], 200);
    t.g.flush_events();
    assert_eq!(
        positions(&t, P1, before),
        [
            "a hidden card was put on position 3 from the top of P0's library",
            bottom
        ]
    );
}

#[test]
fn the_random_order_of_cards_put_on_the_bottom_is_hidden() {
    // Cascade and discover: "Put the exiled cards on the bottom of your library in a random
    // order." Every player saw the cards, but not the order the bottom of the library has.
    cr!("401.2", "701.57a", "702.85a");
    for spell in ["Bloodbraid Elf", "Geological Appraiser"] {
        let mut bottoms = std::collections::BTreeSet::new();
        let mut feeds = std::collections::BTreeSet::new();
        for seed in 0..8 {
            let config = mtg_engine::game::GameConfig {
                seed,
                ..Default::default()
            };
            let mut t = TestGame::with_config(2, config);
            t.g.event_feed.enable();
            t.lands(P0, "Taiga", 4);
            t.library_top(P0, "Grizzly Bears");
            for c in ["Forest", "Island", "Swamp"] {
                t.library_top(P0, c);
            }
            let s = t.hand(P0, spell);
            let before = t.g.event_feed.len();
            t.cast(P0, s).go();
            t.resolve_all();
            let bottom: Vec<String> = t.g.player(P0).library[..3]
                .iter()
                .map(|c| t.g.obj(*c).chars.name.to_string())
                .collect();
            let mut sorted = bottom.clone();
            sorted.sort();
            assert_eq!(sorted, ["Forest", "Island", "Swamp"], "{spell}");
            bottoms.insert(bottom);
            let events = t.g.event_feed.since(before);
            for v in [P0, P1] {
                let put = describe_events(&t.g, Some(v), &events);
                assert_eq!(
                    put.iter().filter(|e| e.kind == "library_position").count(),
                    3
                );
                feeds.insert((v, json(&put)));
            }
        }
        assert!(bottoms.len() > 1, "{spell}: the orders differ");
        assert_eq!(feeds.len(), 2, "{spell}: {feeds:?}");
    }
}

#[test]
fn a_card_put_nth_from_the_top_of_a_smaller_library_is_reported_at_its_bottom() {
    cr!("401.7");
    ruling!(
        "Tolarian Contempt",
        "Every player gets to know whether a card is going to the top or bottom of any library."
    );
    // Chronostutter: "Put target creature into its owner's library second from the top."
    for (cards, at) in [
        (0, "the bottom"),
        (2, "position 2 from the top"),
        (9, "position 2 from the top"),
    ] {
        let mut t = TestGame::new(2);
        t.g.event_feed.enable();
        t.g.players[P1.idx()].library.truncate(cards);
        let bears = t.battlefield(P1, "Grizzly Bears");
        t.lands(P0, "Island", 6);
        let stutter = t.hand(P0, "Chronostutter");
        t.cast(P0, stutter).target(bears).go();
        let before = t.g.event_feed.len();
        t.resolve();
        let lib = &t.g.player(P1).library;
        assert_eq!(lib.len(), cards + 1);
        assert_eq!(lib[cards.saturating_sub(1)], t.g.current(bears));
        assert_eq!(
            positions(&t, P0, before),
            [format!("a hidden card was put on {at} of P1's library")]
        );
    }
}

/// The library cards P0's and P1's observations show.
type LibrarySeen = [Vec<String>; 2];

/// An agent that records, at every decision, the library cards the observations show,
/// accepts optional costs and chooses the objects it was given when offered them.
struct LibraryPeeker {
    seen: std::sync::Arc<std::sync::Mutex<Vec<LibrarySeen>>>,
    choose: Vec<ObjectId>,
}

impl mtg_engine::decision::Agent for LibraryPeeker {
    fn decide(
        &mut self,
        game: &mtg_engine::game::Game,
        _player: PlayerId,
        decision: &Decision,
    ) -> mtg_engine::decision::Answer {
        let seen = [P0, P1].map(|p| library_shown(game, p));
        self.seen.lock().unwrap().push(seen);
        match decision {
            Decision::OptionalCost { .. } => mtg_engine::decision::Answer::Bool(true),
            Decision::ChooseEntities { candidates, .. } => {
                let picks: Vec<Entity> = candidates
                    .iter()
                    .copied()
                    .filter(|e| e.object().is_some_and(|o| self.choose.contains(&o)))
                    .collect();
                mtg_engine::decision::Answer::Entities(picks)
            }
            _ => mtg_engine::decision::Answer::Default,
        }
    }
}

/// The library cards `viewer`'s observation shows, as "position name".
fn library_shown(g: &mtg_engine::game::Game, viewer: PlayerId) -> Vec<String> {
    observe(g, Some(viewer))
        .players
        .iter()
        .flat_map(|p| &p.library_known)
        .map(|(i, c)| format!("{i} {}", c.card.name.as_deref().unwrap_or("?")))
        .collect()
}

/// P0, with `seer` and Silverquill on the battlefield and Ancestral Recall alone in their
/// library, casts Thrill of Possibility, which Silverquill gives casualty: they sacrifice
/// `creature`, which goes to their library instead of dying, before they choose the card to
/// discard. What the observations show of the library at each of the decisions (casualty or
/// not, the creature to sacrifice, the card to discard) and once the spell is cast.
fn library_seen_as_a_spell_is_cast(seer: &str, creature: &str, seed: u64) -> Vec<LibrarySeen> {
    let config = mtg_engine::game::GameConfig {
        seed,
        ..Default::default()
    };
    let mut t = TestGame::with_config(2, config);
    t.battlefield(P0, seer);
    t.battlefield(P0, "Silverquill, the Disputant");
    let creature = t.battlefield(P0, creature);
    t.lands(P0, "Mountain", 2);
    t.g.players[0].library.clear();
    t.library_top(P0, "Ancestral Recall");
    let thrill = t.hand(P0, "Thrill of Possibility");
    let discarded = t.hand(P0, "Plains");
    t.hand(P0, "Forest");
    t.set_step(P0, mtg_engine::turn::Step::PrecombatMain);
    t.g.recompute();
    let seen = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let agent = LibraryPeeker {
        seen: seen.clone(),
        choose: vec![creature, discarded],
    };
    t.g.set_agent(P0, Box::new(agent));
    t.cast(P0, thrill).go();
    assert!(!t.on_battlefield(creature));
    let mut seen = seen.lock().unwrap().clone();
    assert_eq!(seen.len(), 3, "{seen:?}");
    seen.push([P0, P1].map(|p| library_shown(&t.g, p)));
    seen
}

#[test]
fn a_looked_at_top_card_isnt_seen_once_the_library_is_shuffled_as_a_spell_is_cast() {
    cr!("401.2", "401.5", "701.20d", "701.20e");
    ruling!(
        "Bolas's Citadel",
        "If the top card of your library changes while you're casting a spell, playing a land, or activating an ability, you can't look at the new top card until you finish doing so."
    );
    // P0 may look at the top card of their library any time (Bolas's Citadel). Sacrificing
    // Darksteel Colossus shuffles it into their library. Wherever the card that was on top is
    // now, P0 can't see it until the spell is cast, even if it's on top again. (The
    // observation used to go on showing it, with its position.)
    let mut on_top_again = 0;
    for seed in 0..12 {
        let seen = library_seen_as_a_spell_is_cast("Bolas's Citadel", "Darksteel Colossus", seed);
        assert!(seen.iter().all(|s| s[1].is_empty()), "{seen:?}");
        assert_eq!(seen[0][0], ["0 Ancestral Recall"]);
        assert_eq!(seen[1][0], ["0 Ancestral Recall"]);
        assert!(seen[2][0].is_empty(), "{seen:?}");
        // Once the spell is cast, the new top card is seen.
        match seen[3][0][..] {
            [ref c] if c == "0 Ancestral Recall" => on_top_again += 1,
            [ref c] => assert_eq!(c, "0 Darksteel Colossus"),
            _ => panic!("{seen:?}"),
        }
    }
    assert!((1..12).contains(&on_top_again), "{on_top_again}");
}

#[test]
fn a_top_card_isnt_seen_once_it_is_covered_as_a_spell_is_cast() {
    cr!("401.2", "401.5");
    ruling!(
        "Future Sight",
        "If the top card of your library changes while you're casting a spell, playing a land, or activating an ability (most likely because that top card is the card you're playing), the new top card won't be revealed until you finish doing so."
    );
    // Gravebane Zombie is put on top of the library instead of dying. Neither it nor the card
    // now under it is seen until the spell is cast, by P0 alone (Bolas's Citadel) or by both
    // players ("Play with the top card of your library revealed", Future Sight).
    let top = |name: &str| vec![format!("0 {name}")];
    let expected = [
        top("Ancestral Recall"),
        top("Ancestral Recall"),
        vec![],
        top("Gravebane Zombie"),
    ];
    for (seer, both) in [("Bolas's Citadel", false), ("Future Sight", true)] {
        let all = library_seen_as_a_spell_is_cast(seer, "Gravebane Zombie", 0);
        for (seen, expected) in all.iter().zip(&expected) {
            assert_eq!(&seen[0], expected, "{seer}: {all:?}");
            let others = if both { expected.clone() } else { vec![] };
            assert_eq!(seen[1], others, "{seer}: {all:?}");
        }
    }
}

#[test]
fn cards_looked_at_in_a_library_arent_seen_after_the_shuffle() {
    cr!("401.2", "701.20d", "701.20e");
    // Ponder: "Look at the top three cards of your library, then put them back in any order.
    // You may shuffle. Draw a card."
    for shuffle in [false, true] {
        let mut t = TestGame::new(2);
        t.g.event_feed.enable();
        for n in ["Ancestral Recall", "Time Walk", "Mox Sapphire"] {
            t.library_top(P0, n);
        }
        t.lands(P0, "Island", 1);
        let ponder = t.hand(P0, "Ponder");
        t.set_step(P0, mtg_engine::turn::Step::PrecombatMain);
        t.answer_yes(P0, shuffle);
        t.cast(P0, ponder).go();
        t.resolve_all();
        let o = observe(&t.g, Some(P0));
        assert!(o.players[0].library_known.is_empty());
        // One of the three may have been drawn; the others aren't in the observation.
        let all = json(&o);
        let shown = ["Ancestral Recall", "Time Walk", "Mox Sapphire"]
            .iter()
            .filter(|n| all.contains(**n))
            .count();
        assert!(shown <= 1, "{all}");
    }
}

#[test]
fn a_hand_looked_at_isnt_seen_once_its_cards_are_shuffled_away() {
    cr!("400.7", "401.2", "701.20e");
    interp!("looked-at-hand-card-stays-seen");
    // Urza's Bauble: "{T}, Sacrifice this artifact: Look at a card at random in target
    // player's hand. ..." P0 goes on seeing the card in P1's hand. Then Timetwister shuffles
    // the hand into P1's library, and P1 draws it again: P0 sees nothing of it.
    let mut t = TestGame::new(2);
    t.hand(P1, "Counterspell");
    t.lands(P0, "Island", 3);
    let bauble = t.battlefield(P0, "Urza's Bauble");
    let twister = t.hand(P0, "Timetwister");
    t.set_step(P0, mtg_engine::turn::Step::PrecombatMain);
    t.activate(P0, bauble, 0, &[Entity::Player(P1)]).unwrap();
    t.resolve_all();
    assert!(json(&observe(&t.g, Some(P0))).contains("Counterspell"));
    t.cast(P0, twister).go();
    t.resolve_all();
    let o = observe(&t.g, Some(P0));
    let after = json(&o);
    assert!(!after.contains("Counterspell"), "{after}");
    assert!(o.players[1].hand.is_empty());
    assert!(o.players[1].library_known.is_empty());
}

/// "Exile all creature cards from target player's graveyard in a face-down pile, shuffle that
/// pile, then manifest those cards.": the events name the cards exiled, but don't say which
/// face-down creature each is.
#[test]
fn events_dont_tell_which_manifested_creature_is_which() {
    cr!("708.5", "701.40a");
    ruling!(
        "Ghastly Conscription",
        "The pile is shuffled to disguise from your opponents which manifested creature is which."
    );
    let mut t = TestGame::new(2);
    t.g.event_feed.enable();
    let giant = t.hand(P1, "Hill Giant");
    t.library_top(P1, "Grizzly Bears");
    t.lands(P0, "Swamp", 7);
    let spell = t.hand(P0, "Ghastly Conscription");
    let before = t.g.event_feed.len();
    // They're milled and discarded first: those events don't follow the cards either.
    t.g.mill(P1, 1);
    t.g.discard(P1, giant, None);
    t.g.flush_events();
    t.cast(P0, spell).target(Entity::Player(P1)).go();
    t.resolve_all();
    let down: Vec<u32> =
        t.g.permanents()
            .filter(|o| o.face_down)
            .map(|o| o.id.0)
            .collect();
    assert_eq!(down.len(), 2);
    let events = t.g.event_feed.since(before);
    let mut named = 0;
    for e in describe_events(&t.g, Some(P1), &events) {
        if e.text.contains("Grizzly Bears") || e.text.contains("Hill Giant") {
            named += 1;
            assert!(!e.objects.iter().any(|o| down.contains(o)), "{e:?}");
        }
        if e.kind == "discard" {
            assert!(e.text.contains("Hill Giant"), "{e:?}");
        }
    }
    assert!(named >= 4, "milled, discarded and exiled");
}

/// "Each opponent mills X cards. Put all creature cards milled this way onto the battlefield
/// face down under your control.": nothing is shuffled, so everyone knows which is which.
#[test]
fn events_tell_which_face_down_creature_is_which_when_everyone_saw() {
    cr!("708.6");
    let mut t = TestGame::new(2);
    t.g.event_feed.enable();
    for name in ["Grizzly Bears", "Hill Giant"] {
        t.library_top(P1, name);
    }
    t.lands(P0, "Island", 4);
    t.lands(P0, "Swamp", 1);
    let spell = t.hand(P0, "The Cyber-Controller");
    let before = t.g.event_feed.len();
    t.cast(P0, spell).x(2).go();
    t.resolve_all();
    let down: Vec<u32> =
        t.g.permanents()
            .filter(|o| o.face_down)
            .map(|o| o.id.0)
            .collect();
    assert_eq!(down.len(), 2);
    let events = t.g.event_feed.since(before);
    let views = describe_events(&t.g, Some(P1), &events);
    let of = |name: &str| -> Vec<u32> {
        let mut v = views.iter();
        let e = v.find(|e| e.kind == "zone_change" && e.text.contains(name));
        e.unwrap().objects.clone()
    };
    let (bears, giant) = (of("Grizzly Bears"), of("Hill Giant"));
    assert!(bears.len() == 1 && giant.len() == 1 && bears != giant);
    assert!(down.contains(&bears[0]) && down.contains(&giant[0]));
}

/// A discarded card shuffled into the library instead was revealed; one Library of Leng puts on
/// top wasn't.
#[test]
fn a_discarded_card_put_into_the_library_is_named_if_it_was_revealed() {
    cr!("701.9a", "701.20a");
    ruling!("Library of Leng", "the card is not revealed");
    let discard = |leng: bool, name: &str| {
        let mut t = TestGame::new(2);
        t.g.event_feed.enable();
        if leng {
            t.battlefield(P1, "Library of Leng");
            t.answer(P1, DecisionKind::YesNo, Answer::Bool(true));
        }
        let card = t.hand(P1, name);
        let library = t.library_size(P1);
        let before = t.g.event_feed.len();
        t.g.discard(P1, card, None);
        t.g.flush_events();
        assert_eq!(t.library_size(P1), library + 1);
        let events = t.g.event_feed.since(before);
        let v = describe_events(&t.g, Some(P0), &events);
        let e = v.iter().find(|e| e.kind == "discard").unwrap().clone();
        assert!(e.objects.is_empty(), "{e:?}");
        e.text
    };
    assert!(discard(false, "Progenitus").contains("Progenitus"));
    assert!(!discard(true, "Grizzly Bears").contains("Grizzly Bears"));
}

/// What an ability on the stack will note, said as its cost was paid, is known to every player.
#[test]
fn an_opponent_sees_the_mana_an_ability_on_the_stack_will_note() {
    cr!("601.2h", "602.2b", "607.2e");
    interp!("noted-mana-excludes-cost-increases");
    interp!("jeweled-amulet-several-types");
    use mtg_engine::mana::ManaType::{G, R};
    // Each costs {2} more with Suppression Field out. The answers: one of the green mana, then
    // the other, paid Ice Cauldron's increase; green mana paid Jeweled Amulet's {1}.
    let cases: [(&str, &[usize], &str); 2] = [
        ("Ice Cauldron", &[1, 1], "R"),
        ("Jeweled Amulet", &[1], "G"),
    ];
    for (name, answers, noted) in cases {
        let mut t = TestGame::new(2);
        let artifact = t.battlefield(P0, name);
        t.battlefield(P1, "Suppression Field");
        let pool = &mut t.g.players[P0.idx()].mana_pool;
        pool.add_type(R, 1);
        pool.add_type(G, 2);
        if name == "Ice Cauldron" {
            t.answer(P0, DecisionKind::X, Answer::Number(1));
        }
        for k in answers {
            t.answer(P0, DecisionKind::Option, Answer::Index(*k));
        }
        t.activate(P0, artifact, 0, &[]).unwrap();
        for viewer in [Some(P0), Some(P1), None] {
            let o = observe(&t.g, viewer);
            assert_eq!(o.stack[0].notes_mana, [noted], "{name}");
        }
    }
}

#[test]
fn a_card_a_creature_reveals_as_it_explores_is_shown_to_everyone() {
    cr!("701.44a", "701.20a");
    // River Herald Scout: "When this creature enters, it explores."
    let mut t = TestGame::new(2);
    t.g.event_feed.enable();
    t.library_top(P0, "Hill Giant");
    let before = t.g.event_feed.len();
    t.enter(P0, "River Herald Scout");
    t.answer_yes(P0, false);
    t.resolve_all();
    let events = t.g.event_feed.since(before);
    let for_p1 = json(&describe_events(&t.g, Some(P1), &events));
    assert!(for_p1.contains("P0 revealed Hill Giant"), "{for_p1}");
    // It stays on top of the library, no longer revealed.
    let top = *t.g.player(P0).library.last().unwrap();
    assert_eq!(t.obj(top).chars.name, "Hill Giant");
    let p1 = observe(&t.g, Some(P1));
    assert!(p1.players[0].library_known.is_empty());
}

#[test]
fn a_companion_is_shown_to_everyone_for_as_long_as_its_outside_the_game() {
    cr!("103.2b", "702.139a", "701.20a");
    ruling!(
        "Lurrus of the Dream-Den",
        "It remains revealed outside the game as the game begins."
    );
    let mut t = TestGame::new(2);
    t.g.event_feed.enable();
    let lurrus = t.custom(
        P0,
        (*mtg_engine::card::card("Lurrus of the Dream-Den")).clone(),
        mtg_engine::object::Zone::Outside(P0),
    );
    let companion = |t: &TestGame| observe(&t.g, Some(P1)).players[0].companion.clone();
    assert_eq!(companion(&t), None);
    let before = t.g.event_feed.len();
    assert!(mtg_engine::kw::companion::choose_companion(
        &mut t.g, P0, lurrus
    ));
    t.g.flush_events();
    let events = t.g.event_feed.since(before);
    let for_p1 = json(&describe_events(&t.g, Some(P1), &events));
    assert!(
        for_p1.contains("P0 revealed Lurrus of the Dream-Den"),
        "{for_p1}"
    );
    let shown = companion(&t).expect("the companion");
    assert_eq!(shown.id, lurrus.0);
    assert_eq!(shown.card.name.as_deref(), Some("Lurrus of the Dream-Den"));
    // Put into the hand for {3}, it's a card in a hand like any other.
    t.lands(P0, "Plains", 3);
    t.set_step(P0, mtg_engine::turn::Step::PrecombatMain);
    t.g.turn.priority = Some(P0);
    let to_hand = mtg_engine::decision::SpecialAction::CompanionToHand { card: lurrus };
    t.g.perform_action(P0, mtg_engine::decision::Action::Special(to_hand))
        .unwrap();
    assert!(t.in_hand(P0, "Lurrus of the Dream-Den"));
    assert_eq!(companion(&t), None);
    let p1 = observe(&t.g, Some(P1));
    assert_eq!(p1.players[0].hand_count, 1);
    assert!(p1.players[0].hand.is_empty());
}

#[test]
fn goblin_games_numbers_are_hidden_until_every_player_has_chosen() {
    cr!("101.4");
    // "Each player hides at least one item, then all players reveal them simultaneously."
    let mut t = TestGame::new(2);
    t.g.event_feed.enable();
    let seen = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    t.g.set_agent(P1, Box::new(Peeker(seen.clone())));
    t.answer(
        P0,
        DecisionKind::Number,
        mtg_engine::decision::Answer::Number(13),
    );
    t.lands(P0, "Mountain", 7);
    let game = t.hand(P0, "Goblin Game");
    t.set_step(P0, mtg_engine::turn::Step::PrecombatMain);
    let spell = t.cast(P0, game).go().0;
    let before = t.g.event_feed.len();
    t.resolve_all();
    let seen = seen.lock().unwrap();
    assert_eq!(seen.len(), 1, "P1 chose a number");
    assert!(!seen[0].contains("chose 13"), "{}", seen[0]);
    assert!(seen[0].contains("P0 chose secretly"), "{}", seen[0]);
    // Revealed, both numbers are told to everyone.
    let events = t.g.event_feed.since(before);
    let after = json(&describe_events(&t.g, Some(P1), &events));
    for (p, number) in [("P0", 13), ("P1", 3)] {
        let shown = format!("{p} revealed their choice for Goblin Game #{spell}: {number}");
        assert!(after.contains(&shown), "{after}");
    }
    // 20 - 13; and 20 - 3, then half of that, rounded up.
    assert_eq!((t.life(P0), t.life(P1)), (7, 8));
}

#[test]
fn both_creatures_each_player_chose_for_call_to_the_void_are_told() {
    cr!("101.4", "708.2", "708.5");
    interp!("hidden-information");
    ruling!(
        "Call to the Void",
        "Each player then keeps their choices secret until all players simultaneously reveal their choices."
    );
    // "Each player secretly chooses a creature they control and a creature they don't control.
    // Then those choices are revealed."
    let mut t = TestGame::new(2);
    t.g.event_feed.enable();
    let bears = t.battlefield(P0, "Grizzly Bears");
    let akroma = t.battlefield(P1, "Akroma, Angel of Fury");
    assert!(mtg_engine::facedown::turn_face_down(&mut t.g, akroma));
    t.g.recompute();
    for (p, chosen) in [(P0, [bears, akroma]), (P1, [akroma, bears])] {
        for c in chosen {
            t.answer_choose(p, &[Entity::Object(c)]);
        }
    }
    t.lands(P0, "Swamp", 5);
    let void = t.hand(P0, "Call to the Void");
    t.set_step(P0, mtg_engine::turn::Step::PrecombatMain);
    let spell = t.cast(P0, void).go().0;
    let before = t.g.event_feed.len();
    t.resolve_all();
    assert!(!t.on_battlefield(bears) && !t.on_battlefield(akroma));
    // P0 can't look at the face-down creature P1 controls (CR 708.5).
    let bears = format!("Grizzly Bears #{}", bears.0);
    let akroma = format!("face-down creature #{}", akroma.0);
    let events = t.g.event_feed.since(before);
    let told: Vec<String> = describe_events(&t.g, Some(P0), &events)
        .into_iter()
        .map(|e| e.text)
        .filter(|text| text.contains("revealed their choice"))
        .collect();
    let both = [("P0", &bears, &akroma), ("P1", &akroma, &bears)].map(|(p, own, other)| {
        format!("{p} revealed their choice for Call to the Void #{spell}: {own}, {other}")
    });
    assert_eq!(told, both);
}

#[test]
fn a_player_with_no_creature_to_choose_for_call_to_the_void_chose_nothing() {
    cr!("609.3");
    let mut t = TestGame::new(2);
    t.g.event_feed.enable();
    t.lands(P0, "Swamp", 5);
    let void = t.hand(P0, "Call to the Void");
    t.set_step(P0, mtg_engine::turn::Step::PrecombatMain);
    let spell = t.cast(P0, void).go().0;
    let before = t.g.event_feed.len();
    t.resolve_all();
    let events = t.g.event_feed.since(before);
    let told = json(&describe_events(&t.g, Some(P1), &events));
    for p in [P0, P1] {
        let chose = format!("{p} revealed their choice for Call to the Void #{spell}: nothing");
        assert!(told.contains(&chose), "{told}");
    }
}
