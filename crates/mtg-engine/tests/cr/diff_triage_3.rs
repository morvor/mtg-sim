//! Item diff-triage-3: a hybrid Phyrexian symbol announced as one of its colors under a
//! reduction of the other (CR 601.2b, 601.2f), what was attached to a creature that has left
//! the battlefield (CR 608.2h), and the automatic payment of {2/C} symbols.

use mtg_engine::decision::{Answer, Decision};
use mtg_engine::game::Game;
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
    ruling!(
        "Stangg, Echo Warrior",
        "If, for any reason, an Aura token that would be created this way can't be attached to Stangg Twin, that token isn't created."
    );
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

// --- 4c. {2/C} symbols -----------------------------------------------------------------------

/// How many of `lands` casting `card` for its mana cost taps.
fn lands_tapped(card: &str, lands: &[&str], target: bool) -> usize {
    let mut t = TestGame::new(2);
    let x = t.battlefield(P1, "Craw Wurm");
    for l in lands {
        t.battlefield(P0, l);
    }
    t.set_step(P0, Step::PrecombatMain);
    let c = t.hand(P0, card);
    let b = t.cast(P0, c);
    let b = if target { b.target(x) } else { b };
    b.go();
    let tapped = |g: &Game| {
        let mine = g.permanents().filter(|o| o.controller == P0 && o.tapped);
        mine.count()
    };
    tapped(&t.g)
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
fn fewer_mana_isnt_paid_with_life_instead() {
    // K'rrik, Son of Yawgmoth: "For each {B} in a cost, you may pay 2 life rather than pay that
    // mana." The payment made for the player doesn't pay life where mana does.
    cr!("107.4e", "119.4", "601.2h");
    interp!("automatic-mana-payment");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "K'rrik, Son of Yawgmoth");
    let x = t.battlefield(P1, "Craw Wurm");
    for l in ["Plains", "Forest", "Island", "Island"] {
        t.battlefield(P0, l);
    }
    t.set_step(P0, Step::PrecombatMain);
    let c = t.hand(P0, "Kin-Tree Severance");
    t.cast(P0, c).target(x).go();
    let tapped = t.g.permanents().filter(|o| o.tapped).count();
    assert_eq!((tapped, t.life(P0)), (4, 20));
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
