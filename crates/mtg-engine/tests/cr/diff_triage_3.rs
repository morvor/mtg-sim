//! Item diff-triage-3: a hybrid Phyrexian symbol announced as one of its colors under a
//! reduction of the other (CR 601.2b, 601.2f), what was attached to a creature that has left
//! the battlefield (CR 608.2h), and the automatic payment of {2/C} symbols.

use mtg_engine::decision::{Answer, Decision};
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

// --- 1. Hybrid Phyrexian symbols announced as one color -------------------------------------

/// Casts `card` with two `defiler`s, 2 life paid for each, and its hybrid Phyrexian symbol
/// paid as `way`. Returns the names of the lands tapped, and the life paid.
fn cast_with_defilers(card: &str, defiler: &str, way: &str) -> (Vec<String>, i32) {
    for pick in 0..4 {
        let mut t = TestGame::new(2);
        for _ in 0..2 {
            t.battlefield(P0, defiler);
        }
        for land in ["Plains", "Island", "Swamp", "Mountain", "Forest", "Wastes"] {
            t.lands(P0, land, 2);
        }
        t.set_step(P0, Step::PrecombatMain);
        let c = t.hand(P0, card);
        t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(true));
        t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(true));
        t.answer(P0, DecisionKind::Option, Answer::Index(pick));
        t.cast(P0, c).go();
        let chose = t.asked().into_iter().any(|(_, d)| {
            matches!(d, Decision::ChooseOption { prompt, options, .. }
                if prompt.starts_with("How will you pay") && options.get(pick).is_some_and(|o| o == way))
        });
        if !chose {
            continue;
        }
        let mut lands: Vec<String> =
            t.g.permanents()
                .filter(|o| o.controller == P0 && o.tapped && o.is(CardType::Land))
                .map(|o| o.chars.name.to_string())
                .collect();
        lands.sort();
        return (lands, 20 - t.life(P0));
    }
    panic!("{card}: {way} isn't offered");
}

#[test]
fn a_hybrid_phyrexian_symbol_announced_as_a_color_is_only_that_color_to_a_reduction() {
    // Tamiyo costs {2}{G}{G/U/P}{U}. Each Defiler reduces "only the amount of green mana you
    // pay" by {G}: two of them take the {G} and, if it's to be paid with {G}, the {G/U/P}.
    cr!("601.2b", "601.2f", "107.4f", "118.7c");
    interp!("hybrid-half-for-a-reduction");
    let vigor = "Defiler of Vigor"; // {G}
    let dreams = "Defiler of Dreams"; // {U}
    let faith = "Defiler of Faith"; // {W}
    let instinct = "Defiler of Instinct"; // {R}
    let tamiyo = "Tamiyo, Compleated Sage"; // {2}{G}{G/U/P}{U}
    let ajani = "Ajani, Sleeper Agent"; // {1}{G}{G/W/P}{W}
    let lukka = "Lukka, Bound to Ruin"; // {2}{R}{R/G/P}{G}
    let nahiri = "Nahiri, the Unforgiving"; // {1}{R}{R/W/P}{W}
    for (card, defiler, way, mana, colored) in [
        (tamiyo, vigor, "{G}", 3, &["Island"][..]),
        (tamiyo, vigor, "{U}", 4, &["Island", "Island"]),
        (tamiyo, dreams, "{U}", 3, &["Forest"]),
        (tamiyo, dreams, "{G}", 4, &["Forest", "Forest"]),
        (ajani, vigor, "{G}", 2, &["Plains"]),
        (ajani, vigor, "{W}", 3, &["Plains", "Plains"]),
        (ajani, faith, "{W}", 2, &["Forest"]),
        (ajani, faith, "{G}", 3, &["Forest", "Forest"]),
        (lukka, instinct, "{R}", 3, &["Forest"]),
        (lukka, instinct, "{G}", 4, &["Forest", "Forest"]),
        (nahiri, instinct, "{R}", 2, &["Plains"]),
        (nahiri, instinct, "{W}", 3, &["Plains", "Plains"]),
    ] {
        let (lands, life) = cast_with_defilers(card, defiler, way);
        let case = format!("{card} with two {defiler}s, {way}: {lands:?}");
        assert_eq!((lands.len(), life), (mana, 4), "{case}");
        for land in ["Island", "Forest", "Plains", "Mountain"] {
            let least = colored.iter().filter(|l| **l == land).count();
            assert!(
                lands.iter().filter(|l| *l == land).count() >= least,
                "{case}"
            );
        }
    }
    // Announced to be paid with life: neither the {G} nor the {U} takes it.
    assert_eq!(cast_with_defilers(tamiyo, vigor, "2 life").0.len(), 3);
}

#[test]
fn north_star_pays_a_hybrid_phyrexian_symbol_announced_as_a_color() {
    // "For one spell this turn, you may spend mana as though it were mana of any type to pay
    // that spell's mana cost." Tamiyo's {G/U/P} announced as {U} is a part of the mana cost
    // still: with two Defilers of Vigor she costs {2}{U}{U}, which four Mountains pay then.
    cr!("601.2b", "601.2f", "609.4b", "107.4f");
    interp!("hybrid-half-for-a-reduction");
    for (star, castable) in [(true, true), (false, false)] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        for _ in 0..2 {
            t.battlefield(P0, "Defiler of Vigor");
        }
        if star {
            let star = t.battlefield(P0, "North Star");
            t.lands(P0, "Swamp", 4);
            t.activate(P0, star, 0, &[]).unwrap();
            t.resolve_all();
        }
        let mountains = t.lands(P0, "Mountain", 4);
        let tamiyo = t.hand(P0, "Tamiyo, Compleated Sage");
        t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(true));
        t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(true));
        // {G/U/P}: either way, {G}, {U} or 2 life.
        t.answer(P0, DecisionKind::Option, Answer::Index(2));
        let r = t.cast(P0, tamiyo).try_go();
        assert_eq!(r.is_ok(), castable, "North Star {star}: {r:?}");
        let tapped = mountains.iter().filter(|l| t.g.obj(**l).tapped).count();
        assert_eq!(tapped, if castable { 4 } else { 0 });
        // 2 life for each Defiler, and none for the symbol.
        assert_eq!(t.life(P0), if castable { 16 } else { 20 });
    }
}

// --- 4a. What was attached to a creature that left the battlefield --------------------------

fn attach_new(t: &mut TestGame, name: &str, to: ObjectId) -> ObjectId {
    let a = t.battlefield(P0, name);
    assert!(t.g.attach(a, Entity::Object(to)), "{name}");
    a
}

/// Attacks with `who`, and stops with the attack trigger on the stack.
fn attack_trigger(t: &mut TestGame, who: ObjectId) {
    t.set_step(P0, Step::BeginningOfCombat);
    let attack = Answer::Attackers(vec![(who, Entity::Player(P1))]);
    t.answer(P0, DecisionKind::Attackers, attack);
    t.advance_to_step(Step::DeclareAttackers);
    t.settle();
    assert_eq!(t.stack_len(), 1);
}

fn tokens(t: &TestGame, name: &str) -> Vec<ObjectId> {
    let mut v = t.named_on_battlefield(name);
    v.retain(|o| t.obj_now(*o).is_token());
    v
}

#[test]
fn stangg_twin_gets_copies_of_what_was_attached_to_stangg_as_it_left() {
    // "Create Stangg Twin ... For each Aura and Equipment attached to Stangg, create a token
    // that's a copy of it attached to Stangg Twin."
    cr!("608.2h", "113.7a", "704.5m", "701.3d", "707.2", "702.26b");
    for response in [
        "none",
        "destroyed",
        "exiled",
        "phased out",
        "splitter moved",
        "aura gone",
    ] {
        let mut t = TestGame::new(2);
        let stangg = t.battlefield(P0, "Stangg, Echo Warrior");
        let bears = t.battlefield(P0, "Grizzly Bears");
        let aura = attach_new(&mut t, "Holy Strength", stangg);
        let splitter = attach_new(&mut t, "Bonesplitter", stangg);
        // Enchants something else.
        attach_new(&mut t, "Unholy Strength", bears);
        attack_trigger(&mut t, stangg);
        match response {
            "destroyed" => {
                t.g.destroy(stangg, None);
            }
            "exiled" => {
                t.g.exile_object(stangg, None);
            }
            "phased out" => mtg_engine::kw::phasing::phase_out(&mut t.g, vec![stangg]),
            // Attached to another creature, then Stangg dies.
            "splitter moved" => {
                assert!(t.g.attach(splitter, Entity::Object(bears)));
                t.g.destroy(stangg, None);
            }
            "aura gone" => {
                t.g.destroy(aura, None);
            }
            _ => {}
        }
        t.settle();
        let dead = matches!(response, "destroyed" | "exiled" | "splitter moved");
        assert_eq!(t.on_battlefield(stangg), !dead, "{response}");
        assert_eq!(
            t.in_graveyard(P0, "Holy Strength"),
            dead || response == "aura gone"
        );
        t.resolve();
        let [twin] = t.named_on_battlefield("Stangg Twin")[..] else {
            panic!("{response}: {}", t.dump_log());
        };
        let strength = usize::from(response != "aura gone");
        let split = usize::from(response != "splitter moved");
        for (name, n) in [
            ("Holy Strength", strength),
            ("Bonesplitter", split),
            ("Unholy Strength", 0),
        ] {
            let copies = tokens(&t, name);
            assert_eq!(copies.len(), n, "{response}: {name}");
            for c in copies {
                assert_eq!(t.obj_now(c).attached_to, Some(Entity::Object(twin)));
            }
        }
        let (s, b) = (strength as i32, split as i32);
        assert_eq!(t.pt(twin), (3 + s + 2 * b, 4 + 2 * s), "{response}");
        // "Sacrifice all tokens created this way at the beginning of the next end step."
        t.advance_to(P0, Step::End);
        t.settle();
        t.resolve_all();
        for name in ["Stangg Twin", "Holy Strength", "Bonesplitter"] {
            assert_eq!(tokens(&t, name).len(), 0, "{response}: {name}");
        }
    }
}

#[test]
fn an_aura_token_that_stangg_twin_cant_have_isnt_created() {
    // Divine Visitation: "If one or more creature tokens would be created under your control,
    // that many 4/4 white Angel creature tokens with flying and vigilance are created instead."
    // Roots: "Enchant creature without flying". Stangg has it, the Angel can't.
    cr!("303.4i", "614.1a", "608.2h");
    ruling!(
        "Stangg, Echo Warrior",
        "If, for any reason, an Aura token that would be created this way can't be attached to Stangg Twin, that token isn't created."
    );
    ruling!(
        "Stangg, Echo Warrior",
        "If a replacement effect causes the created tokens to have different characteristics"
    );
    for (visitation, dies) in [(false, false), (true, false), (true, true)] {
        let mut t = TestGame::new(2);
        let stangg = t.battlefield(P0, "Stangg, Echo Warrior");
        for aura in ["Roots", "Holy Strength", "Bonesplitter"] {
            attach_new(&mut t, aura, stangg);
        }
        if visitation {
            t.battlefield(P0, "Divine Visitation");
        }
        attack_trigger(&mut t, stangg);
        if dies {
            t.g.destroy(stangg, None);
            t.settle();
        }
        t.resolve();
        let twin = if visitation {
            "Angel Token"
        } else {
            "Stangg Twin"
        };
        let [twin] = t.named_on_battlefield(twin)[..] else {
            panic!("{visitation}, {dies}: {}", t.dump_log());
        };
        assert_eq!(tokens(&t, "Roots").len(), usize::from(!visitation));
        for name in ["Holy Strength", "Bonesplitter"] {
            let [token] = tokens(&t, name)[..] else {
                panic!("{visitation}, {dies}: {name}: {}", t.dump_log());
            };
            assert_eq!(t.obj_now(token).attached_to, Some(Entity::Object(twin)));
        }
        // "Sacrifice all tokens created this way": the Angel too.
        t.advance_to(P0, Step::End);
        t.settle();
        t.resolve_all();
        assert!(!t.on_battlefield(twin), "{visitation}, {dies}");
    }
}

#[test]
fn arna_kennerud_copies_what_was_attached_to_a_modified_creature_that_left() {
    // "Then for each nontoken permanent attached to it, create a token that's a copy of that
    // permanent attached to that creature." The creature is gone: the Aura token isn't
    // created, and the Equipment token isn't attached.
    cr!("608.2h", "303.4i", "301.5e", "701.3d");
    ruling!(
        "Arna Kennerüd, Skycaptain",
        "If, for any reason, an Aura token that would be created with Arna Kennerüd's last ability can't be attached to the appropriate creature, that token isn't created. If an Equipment token that can't be attached to the appropriate creature would be created, that token enters the battlefield unattached."
    );
    // Also when the Equipment left with the creature: it was attached to it as the creature
    // last existed on the battlefield.
    for (gone, strengths) in [("nothing", 1), ("the creature", 0), ("both", 0)] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Arna Kennerüd, Skycaptain");
        let bears = t.battlefield(P0, "Grizzly Bears");
        attach_new(&mut t, "Holy Strength", bears);
        let axe = attach_new(&mut t, "Bonesplitter", bears);
        attack_trigger(&mut t, bears);
        let dies = gone != "nothing";
        if dies {
            let both = [bears, axe];
            let n = if gone == "both" { 2 } else { 1 };
            t.g.destroy_all(both[..n].to_vec(), None, false);
            t.settle();
            assert!(t.in_graveyard(P0, "Grizzly Bears"));
        }
        t.resolve();
        t.settle();
        assert_eq!(tokens(&t, "Holy Strength").len(), strengths, "{gone}");
        let [splitter] = tokens(&t, "Bonesplitter")[..] else {
            panic!("{gone}: {}", t.dump_log());
        };
        let on = (!dies).then_some(Entity::Object(bears));
        assert_eq!(t.obj_now(splitter).attached_to, on, "{gone}");
    }
}

// --- 4b. Questions about what another player does --------------------------------------------

fn questions(t: &TestGame, p: PlayerId) -> Vec<String> {
    let of = |(q, d): (PlayerId, Decision)| match d {
        Decision::YesNo { prompt, .. } if q == p => Some(prompt),
        _ => None,
    };
    t.asked().into_iter().filter_map(of).collect()
}

#[test]
fn a_question_to_the_player_who_performs_an_instruction_says_you() {
    // "That creature's controller may sacrifice a land of their choice. If the player does,
    // they may copy this spell and may choose a new target for that copy."
    cr!("608.2c", "608.2d");
    for (controller, other) in [(P1, P0), (P0, P1)] {
        let mut t = TestGame::new(2);
        let giant = t.battlefield(controller, "Hill Giant");
        t.lands(controller, "Forest", 1);
        t.lands(P0, "Plains", 2);
        t.set_step(P0, Step::PrecombatMain);
        let chain = t.hand(P0, "Chain of Silence");
        t.cast(P0, chain).target(giant).go();
        t.resolve_all();
        let asked = questions(&t, controller);
        assert_eq!(
            asked.first().map(String::as_str),
            Some("You may sacrifice a land. If you do, you may copy Chain of Silence, then you may choose new targets for the copy."),
        );
        assert!(questions(&t, other).is_empty());
    }
}

#[test]
fn a_question_names_the_player_a_delayed_trigger_is_for() {
    // "Whenever a player casts a spell, they may pay {1}. If the player does, they draw a card
    // at the beginning of the next end step."
    cr!("603.7", "608.2c");
    for controller in [P0, P1] {
        let mut t = TestGame::new(2);
        t.battlefield(controller, "Horn of Plenty");
        t.lands(P0, "Forest", 2);
        t.set_step(P0, Step::PrecombatMain);
        let elves = t.hand(P0, "Llanowar Elves");
        t.cast(P0, elves).go();
        t.settle();
        t.resolve();
        assert_eq!(
            questions(&t, P0),
            ["Pay {1}? If you do, at the beginning of the next end step, draw a card"],
            "{controller:?}'s Horn of Plenty"
        );
    }
}

/// The questions `p` was asked while something resolved, choices of permanents included.
fn questions_and_choices(t: &TestGame, p: PlayerId) -> Vec<String> {
    let of = |(q, d): (PlayerId, Decision)| match d {
        Decision::YesNo { prompt, .. } | Decision::ChooseEntities { prompt, .. } if q == p => {
            Some(prompt)
        }
        _ => None,
    };
    t.asked().into_iter().filter_map(of).collect()
}

#[test]
fn a_question_about_several_players_says_who_does_what() {
    cr!("608.2c", "608.2d");
    let main = |t: &mut TestGame| t.set_step(P0, Step::PrecombatMain);
    // "For each player, choose a creature that player controls. Each player sacrifices all
    // creatures they control not chosen this way."
    let mut t = TestGame::new(2);
    let wanderer = t.battlefield(P0, "The Eternal Wanderer");
    for p in [P0, P1] {
        t.battlefield(p, "Grizzly Bears");
        t.battlefield(p, "Hill Giant");
    }
    main(&mut t);
    t.activate(P0, wanderer, 2, &[]).unwrap();
    t.resolve();
    let then = "Each player sacrifices each other creature they control";
    assert_eq!(
        questions_and_choices(&t, P0),
        [
            format!("Choose a creature you control on the battlefield. {then}"),
            format!("Choose a creature P1 controls on the battlefield. {then}"),
        ]
    );

    // "Starting with you and proceeding in the chosen direction, each player chooses a creature
    // controlled by the next player in that direction. Each player gains control of the creature
    // they chose."
    let mut t = TestGame::new(2);
    for p in [P0, P1] {
        t.battlefield(p, "Grizzly Bears");
        t.battlefield(p, "Hill Giant");
    }
    t.lands(P0, "Island", 4);
    main(&mut t);
    let order = t.hand(P0, "Order of Succession");
    t.cast(P0, order).go();
    t.resolve();
    for (p, whose) in [(P0, "P1"), (P1, "P0")] {
        let asked = questions_and_choices(&t, p);
        let about = |q: &String| q.starts_with(&format!("Choose a creature {whose} controls"));
        let asked: Vec<_> = asked.into_iter().filter(about).collect();
        assert_eq!(asked.len(), 1, "{asked:?}");
        let (_, then) = asked[0].split_once(". ").unwrap();
        // (Not "P0 controls" and "P1 controls", which is so only for the one who's asked.)
        assert!(then.starts_with("Each player gains control of"), "{then}");
        assert!(!then.contains("P0") && !then.contains("P1"), "{then}");
        assert!(
            then.contains("the next player in the chosen direction"),
            "{then}"
        );
    }

    // "Each player may discard their hand and draw five cards. Then Snort deals 5 damage to
    // each opponent who discarded their hand this way."
    let mut t = TestGame::new(2);
    for p in [P0, P1] {
        t.hand(p, "Grizzly Bears");
    }
    t.lands(P0, "Mountain", 4);
    main(&mut t);
    let snort = t.hand(P0, "Snort");
    t.cast(P0, snort).go();
    t.resolve();
    let own = "You may discard your hand, then draw five cards.";
    assert_eq!(questions_and_choices(&t, P0), [own]);
    assert_eq!(
        questions_and_choices(&t, P1),
        [format!("{own} Snort deals 5 damage to you.")]
    );

    // "At the beginning of your upkeep, each opponent may create a Treasure token. For each
    // opponent who does, you create a Treasure token."
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Tempting Contract");
    t.set_step(P1, Step::End);
    t.advance_to(P0, Step::Upkeep);
    t.settle();
    t.resolve();
    assert_eq!(
        questions_and_choices(&t, P1),
        ["You may create a Treasure token. P0 creates a Treasure token."]
    );

    // "Whenever a token enters, you may have target player other than its controller create a
    // token that's a copy of it, then you draw a card if an opponent created a token this way."
    for (maker, question) in [
        (
            P0,
            "You may have P1 create a token that's a copy of Saproling Token. Draw a card.",
        ),
        (
            P1,
            "You may create a token that's a copy of Saproling Token.",
        ),
    ] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Lucy MacLean, Positively Armed");
        t.lands(maker, "Forest", 1);
        t.set_step(maker, Step::PrecombatMain);
        let sprout = t.hand(maker, "Sprout");
        t.cast(maker, sprout).go();
        t.resolve();
        t.settle();
        t.resolve();
        let asked = questions_and_choices(&t, P0);
        assert_eq!(asked.first().map(String::as_str), Some(question));
    }

    // "Whenever Neyam Shai Murad deals combat damage to a player, you may have that player
    // return target permanent card from their graveyard to their hand. If you do, that player
    // chooses a permanent card in your graveyard ..."
    let mut t = TestGame::new(2);
    let neyam = t.battlefield(P0, "Neyam Shai Murad");
    t.graveyard(P1, "Hill Giant");
    t.graveyard(P0, "Grizzly Bears");
    t.set_step(P0, Step::PrecombatMain);
    t.attack(&[(neyam, Entity::Player(P1))], &[]);
    let asked = questions_and_choices(&t, P0);
    let question = "You may have P1 return Hill Giant to its owner's hand. If you do, P1 chooses a permanent card in your graveyard";
    assert!(
        asked.len() == 1 && asked[0].starts_with(question),
        "{asked:?}"
    );

    // "At the beginning of combat on each opponent's turn, that player may exile a card from
    // their graveyard. If the player doesn't, creatures they control can't attack you this turn."
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Web of Inertia");
    t.graveyard(P1, "Hill Giant");
    t.set_step(P1, Step::PrecombatMain);
    t.advance_to(P1, Step::BeginningOfCombat);
    t.settle();
    t.resolve();
    let question = "You may exile a card in your graveyard. If you don't, creatures you control can't attack P0 this turn.";
    let asked = questions_and_choices(&t, P1);
    assert_eq!(asked.first().map(String::as_str), Some(question));

    // "Whenever Willie Lumpkin deals combat damage to an opponent, you draw a card and that
    // player may draw a card. If they do, that player can't attack you or permanents you
    // control during their next turn."
    let mut t = TestGame::new(2);
    let willie = t.battlefield(P0, "Willie Lumpkin, Postman");
    t.set_step(P0, Step::PrecombatMain);
    t.attack(&[(willie, Entity::Player(P1))], &[]);
    assert_eq!(
        questions_and_choices(&t, P1),
        ["You may draw a card. If you do, during your next turn, creatures you control can't attack P0. Creatures you control can't attack a permanent P0 controls."]
    );
}

#[test]
fn a_question_before_an_opponent_is_chosen_doesnt_name_the_last_one() {
    cr!("608.2c", "608.2d");
    // "At the beginning of each player's upkeep, that player gains control of this enchantment.
    // When you gain control of this enchantment from another player, choose a creature you
    // control and an opponent. Flip a coin. If you lose the flip, that opponent gains control of
    // that creature." P1 chose P0 the turn before.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Risky Move");
    for p in [P0, P1] {
        t.battlefield(p, "Grizzly Bears");
        t.battlefield(p, "Hill Giant");
    }
    t.set_step(P0, Step::End);
    for p in [P1, P0] {
        t.advance_to(p, Step::Upkeep);
        for _ in 0..2 {
            t.settle();
            t.resolve();
        }
        let asked = questions_and_choices(&t, p);
        assert_eq!(
            asked.first().map(String::as_str),
            Some("Choose a creature you control on the battlefield. Choose an opponent. Flip a coin. If you lose the flip, that player gains control of it"),
            "{asked:?}"
        );
    }
}

// --- 4c. {2/C} symbols -----------------------------------------------------------------------

/// What P0, whose permanents are `board`, pays to cast `card`: how many of them are tapped, the
/// names of those that are gone, and life.
fn paid(card: &str, board: &[&str], target: bool) -> (usize, Vec<String>, i32) {
    let mut t = TestGame::new(2);
    let x = t.battlefield(P1, "Craw Wurm");
    let mine: Vec<_> = board.iter().map(|b| t.battlefield(P0, b)).collect();
    t.set_step(P0, Step::PrecombatMain);
    let c = t.hand(P0, card);
    let b = t.cast(P0, c);
    let b = if target { b.target(x) } else { b };
    b.go();
    let there = |o: &&ObjectId| t.on_battlefield(**o);
    let tapped = mine.iter().filter(there).filter(|o| t.obj_now(**o).tapped);
    let gone = mine.iter().zip(board).filter(|(o, _)| !there(o));
    let gone = gone.map(|(_, name)| name.to_string()).collect();
    (tapped.count(), gone, 20 - t.life(P0))
}

/// How many of `lands` casting `card` for its mana cost taps.
fn lands_tapped(card: &str, lands: &[&str], target: bool) -> usize {
    paid(card, lands, target).0
}

#[test]
fn a_monocolored_hybrid_symbol_isnt_paid_with_two_mana_where_one_would_do() {
    // Kin-Tree Severance costs {2/W}{2/B}{2/G}: Bayou, Savannah and Scrubland pay it, one mana
    // for each symbol, whichever is listed first.
    cr!("107.4e", "601.2h");
    interp!("automatic-mana-payment");
    let duals = ["Bayou", "Savannah", "Scrubland"];
    for order in [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ] {
        let mut lands: Vec<&str> = order.iter().map(|i| duals[*i]).collect();
        lands.extend(["Island", "Island"]);
        assert_eq!(
            lands_tapped("Kin-Tree Severance", &lands, true),
            3,
            "{lands:?}"
        );
        lands.rotate_right(2);
        assert_eq!(
            lands_tapped("Kin-Tree Severance", &lands, true),
            3,
            "{lands:?}"
        );
    }
    // One symbol, or two, has to take two mana.
    let one = ["Savannah", "Plains", "Island", "Island", "Island"];
    assert_eq!(lands_tapped("Kin-Tree Severance", &one, true), 4);
    let two = ["Plains", "Island", "Island", "Island", "Island"];
    assert_eq!(lands_tapped("Kin-Tree Severance", &two, true), 5);
}

#[test]
fn a_monocolored_hybrid_symbol_is_paid_with_two_mana_rather_than_at_a_dearer_price() {
    // Savannah, Scrubland and two Islands pay Kin-Tree Severance's {2/W}{2/B}{2/G}, with two
    // mana for one of the symbols. The fifth permanent would pay it with one, but not for a {T}
    // alone: it's sacrificed, or it deals damage or costs life.
    cr!("107.4e", "601.2g", "601.2h");
    interp!("automatic-mana-payment");
    for dear in [
        "Blood Pet",
        "Lotus Petal",
        "Llanowar Wastes",
        "Mana Confluence",
    ] {
        let mut board = vec!["Savannah", "Scrubland", "Island", "Island", dear];
        for _ in 0..board.len() {
            board.rotate_right(1);
            let paid = paid("Kin-Tree Severance", &board, true);
            assert_eq!(paid, (4, vec![], 0), "{board:?}");
        }
    }
    // What has to be paid so is as little as can be. Beseech the Queen costs {2/B}{2/B}{2/B}.
    for (card, board, target, tapped, gone) in [
        (
            "Beseech the Queen",
            &[
                "Blood Pet",
                "Blood Pet",
                "Island",
                "Island",
                "Island",
                "Island",
                "Blood Pet",
            ][..],
            false,
            4,
            vec!["Blood Pet"],
        ),
        (
            "Kin-Tree Severance",
            &[
                "Lotus Petal",
                "Lotus Petal",
                "Swamp",
                "Lotus Petal",
                "Island",
                "Island",
            ],
            true,
            3,
            vec!["Lotus Petal"],
        ),
        // Two lands and the Bears' mana pay two of the symbols: one Bears.
        (
            "Beseech the Queen",
            &[
                "Phyrexian Altar",
                "Grizzly Bears",
                "Grizzly Bears",
                "Swamp",
                "Island",
                "Island",
            ],
            false,
            3,
            vec!["Grizzly Bears"],
        ),
    ] {
        assert_eq!(
            paid(card, board, target),
            (tapped, gone.into_iter().map(String::from).collect(), 0),
            "{card}: {board:?}"
        );
    }
}

#[test]
fn one_dear_source_isnt_replaced_by_a_dearer_one() {
    // Two Swamps pay two of Beseech the Queen's {2/B}{2/B}{2/B}; the third takes Blood Pet's
    // {B} ("Sacrifice this creature: Add {B}."), not a card from the hand for Cadaverous Bloom's
    // ("Exile a card from your hand: Add {B}{B} or {G}{G}.").
    cr!("107.4e", "601.2g", "601.2h");
    interp!("automatic-mana-payment");
    let mut t = TestGame::new(2);
    let pet = t.battlefield(P0, "Blood Pet");
    t.battlefield(P0, "Cadaverous Bloom");
    let kept = t.hand(P0, "Grizzly Bears");
    let lands = t.lands(P0, "Swamp", 2);
    t.set_step(P0, Step::PrecombatMain);
    let queen = t.hand(P0, "Beseech the Queen");
    t.cast(P0, queen).go();
    assert!(lands.iter().all(|l| t.obj_now(*l).tapped));
    assert_eq!(t.zone(pet), Zone::Graveyard(P0));
    assert_eq!(t.zone(kept), Zone::Hand(P0));
}

#[test]
fn fewer_mana_isnt_paid_with_life_instead() {
    // K'rrik, Son of Yawgmoth: "For each {B} in a cost, you may pay 2 life rather than pay that
    // mana." The payment made for the player doesn't pay life where mana does.
    cr!("107.4e", "119.4", "601.2h");
    interp!("automatic-mana-payment");
    let krrik = "K'rrik, Son of Yawgmoth";
    for (card, lands, target, life) in [
        (
            "Kin-Tree Severance",
            &["Plains", "Forest", "Island", "Island"][..],
            true,
            0,
        ),
        // Two of three {2/B}: with four Islands rather than two and 2 life.
        (
            "Beseech the Queen",
            &["Island", "Island", "Swamp", "Island", "Island"],
            false,
            0,
        ),
        // One of them has to be paid with 2 life, not two.
        (
            "Beseech the Queen",
            &["Island", "Swamp", "Island"],
            false,
            2,
        ),
        // {W}{B}: Savannah's {W} and Scrubland's {B}, not Scrubland's {W} and 2 life.
        ("Zealous Persecution", &["Scrubland", "Savannah"], false, 0),
        ("Zealous Persecution", &["Scrubland"], false, 2),
    ] {
        let mut board = vec![krrik];
        board.extend(lands);
        assert_eq!(paid(card, &board, target), (lands.len(), vec![], life));
    }
}

// --- 4d. The minimum total cost, with mana that can't be spent on the spell -------------------

#[test]
fn trinisphere_settles_the_ways_of_paying_with_mana_the_spell_can_be_paid_with() {
    // Gut Shot costs {R/P}. How it's paid is left to the automatic payment, and decides what
    // Trinisphere adds: {2}{R}, or {3} and 2 life. Ancient Ziggurat's {R} can be spent "only
    // to cast a creature spell", so {2}{R} can't be paid with it (CR 106.6).
    cr!("601.2f", "601.2h", "106.6", "107.4f", "118.3");
    ruling!("Trinisphere", "Finally, apply Trinisphere's effect");
    for (red, life) in [("Ancient Ziggurat", 2), ("Mountain", 0)] {
        let mut t = TestGame::new(2);
        t.battlefield(P1, "Trinisphere");
        t.battlefield(P0, red);
        t.lands(P0, "Island", 3);
        t.set_step(P0, Step::PrecombatMain);
        let shot = t.hand(P0, "Gut Shot");
        t.cast(P0, shot).target(P1).go();
        let tapped = |name: &str| {
            let mine = t.named_on_battlefield(name).into_iter();
            mine.filter(|l| t.obj_now(*l).tapped).count()
        };
        assert_eq!(20 - t.life(P0), life, "{red}");
        let from_red = usize::from(life == 0);
        assert_eq!(
            (tapped(red), tapped("Island")),
            (from_red, 3 - from_red),
            "{red}"
        );
    }
}
