//! What the payments offered for a mana cost say they cost (CR 601.2g-h) is what's taken: the
//! situations in which one permanent's mana ability takes, taps or changes what another planned with
//! it counts, needs or deals (register `automatic-mana-payment`, `payments-offered`). Random boards:
//! `r601_002g_a_payment_costs_what_it_says.rs`.

use crate::r105_util::card_from_text;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::{ManaCost, SpendContext};
use mtg_engine::mana_abilities::{pay_mana, payments::MAY_BE_OTHERS};
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

fn main_phase(board: &[&str]) -> TestGame {
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    for name in board {
        t.battlefield(P0, name);
    }
    t
}

/// The questions which payment is made: what each asked, and the texts of the options.
fn questions(t: &TestGame) -> Vec<(String, Vec<String>)> {
    let of = |(_, d): (PlayerId, Decision)| match d {
        Decision::ChoosePayment {
            prompt, options, ..
        } => Some((prompt, options.into_iter().map(|o| o.text).collect())),
        _ => None,
    };
    t.asked().into_iter().filter_map(of).collect()
}

/// The options of the only question; none if it wasn't asked.
fn options(t: &TestGame) -> Vec<String> {
    let mut all = questions(t);
    assert!(all.len() < 2, "{all:?}");
    all.pop().map_or(Vec::new(), |(_, options)| options)
}

/// `P0` pays the mana `cost` with their `k`th payment of those offered. Those offered.
fn pay(t: &mut TestGame, cost: &str, k: usize) -> Vec<String> {
    let before = questions(t).len();
    t.answer(P0, DecisionKind::Payment, Answer::Index(k));
    let cost = ManaCost::parse(cost).unwrap();
    let paid = pay_mana(&mut t.g, P0, &cost, &SpendContext::default(), None);
    assert!(paid.is_some(), "{}", t.dump_log());
    t.g.flush_events();
    t.settle();
    t.resolve_all();
    let mut all = questions(t).split_off(before);
    assert!(all.len() < 2, "{all:?}");
    all.pop().map_or(Vec::new(), |(_, options)| options)
}

fn left(t: &TestGame, name: &str) -> usize {
    t.named_on_battlefield(name).len()
}

const PETAL: &str = "sacrifice Lotus Petal";
const CAVES: &str = "1 damage from Caves of Koilos";
const CITY: &str = "1 damage from City of Brass";
const PET: &str = "sacrifice Blood Pet";

// --- Life and damage -------------------------------------------------------------------------------

#[test]
fn the_life_the_rest_of_the_cost_takes_counts_against_damage() {
    cr!("601.2g", "602.2b", "119.4", "704.5a");
    interp!("automatic-mana-payment");
    // "{1}{B}, Pay 2 life: Draw a card." At 3 life the Caves' 1 damage is what kills.
    for (life, k, first, after) in [
        (20, 0, CAVES, 17),
        (4, 0, CAVES, 1),
        (3, 0, PET, 1),
        (3, 1, PET, 0),
    ] {
        let mut t = main_phase(&["Wastes", "Caves of Koilos", "Blood Pet"]);
        let erebos = t.battlefield(P0, "Erebos, God of the Dead");
        t.g.players[0].life = life;
        t.answer(P0, DecisionKind::Payment, Answer::Index(k));
        t.activate(P0, erebos, 0, &[]).unwrap();
        t.settle();
        let options = options(&t);
        assert_eq!((options.len(), options[0].as_str()), (2, first), "{life}");
        assert_eq!(t.life(P0), after);
        assert_eq!(t.has_lost(P0), after == 0);
        assert_eq!(left(&t, "Blood Pet"), usize::from(options[k] != PET));
    }
}

#[test]
fn sources_that_cost_the_same_but_make_different_mana_are_used_together() {
    cr!("601.2g", "605.3a");
    interp!("automatic-mana-payment", "payments-offered");
    // Nurturing Peatland "{T}, Pay 1 life: Add {B} or {G}.", Silent Clearing "... {W} or {B}."
    let lands = ["Nurturing Peatland", "Silent Clearing"];
    for (k, life, pets) in [(0, 18, 2), (1, 19, 1), (2, 20, 0)] {
        let mut t = main_phase(&[lands[0], lands[1], "Blood Pet", "Blood Pet"]);
        let each = pay(&mut t, "{B}{B}", k);
        assert_eq!(
            each,
            [
                "pay 2 life",
                "pay 1 life and sacrifice Blood Pet",
                "sacrifice 2 × Blood Pet",
            ]
        );
        assert_eq!((t.life(P0), left(&t, "Blood Pet")), (life, pets));
    }
    // With {B}{G}, only the Peatland makes the {G}.
    let mut t = main_phase(&[lands[0], lands[1], "Blood Pet"]);
    assert_eq!(
        pay(&mut t, "{B}{G}", 0),
        ["pay 2 life", "pay 1 life and sacrifice Blood Pet"]
    );
}

#[test]
fn damage_is_told_as_it_will_be_dealt() {
    cr!("601.2g", "614.1a", "615.1a", "615.7", "616.1");
    interp!("automatic-mana-payment");
    for land in ["Caves of Koilos", "City of Brass"] {
        // "If a source would deal damage to a permanent or player, it deals double that damage to
        // that permanent or player instead."
        let twice = format!("2 damage from {land}");
        for (life, first, after) in [(20, &*twice, 18), (2, PET, 2)] {
            let mut t = main_phase(&[land, "Blood Pet", "Furnace of Rath"]);
            t.g.players[0].life = life;
            let options = pay(&mut t, "{B}", 0);
            assert_eq!((options.len(), options[0].as_str()), (2, first), "{land}");
            assert_eq!(t.life(P0), after);
        }
        // "If a source would deal damage to you, prevent 1 of that damage.": nothing to ask.
        let mut t = main_phase(&[land, "Blood Pet", "Urza's Armor"]);
        assert_eq!(pay(&mut t, "{B}", 1), [""; 0], "{land}");
        assert_eq!((t.life(P0), left(&t, "Blood Pet")), (20, 1));
        // "{T}: Prevent the next 1 damage that would be dealt to any target this turn.": the damage
        // of one of two lands.
        let shielded = |board: &[&str]| {
            let mut t = main_phase(board);
            let healer = t.battlefield(P0, "Samite Healer");
            t.activate(P0, healer, 0, &[P0.into()]).unwrap();
            t.resolve_all();
            t
        };
        let mut t = shielded(&[land, "Blood Pet"]);
        assert_eq!(pay(&mut t, "{B}", 1), [""; 0], "{land}");
        assert_eq!((t.life(P0), left(&t, "Blood Pet")), (20, 1));
        for k in [0, 1] {
            let mut t = shielded(&[land, land, "Blood Pet"]);
            let once = format!("1 damage from {land}");
            assert_eq!(pay(&mut t, "{B}{B}", k), [&once, PET]);
            assert_eq!(t.life(P0), 19 + k as i32, "{land}");
            assert_eq!(left(&t, "Blood Pet"), 1 - k);
        }
    }
}

#[test]
fn life_not_paid_but_replaced_is_told_as_what_happens() {
    cr!("601.2h", "614.1a", "119.4");
    interp!("automatic-mana-payment");
    // "If you would pay life while your library has at least that many cards in it, exile that many
    // cards from the top of your library instead."
    for k in [0, 1] {
        let mut t = main_phase(&["Mana Confluence", "Blood Pet", "Ashiok, Wicked Manipulator"]);
        let top = t.library_top(P0, "Hill Giant");
        let library = t.library_size(P0);
        assert_eq!(
            pay(&mut t, "{B}", k),
            ["exile the top card of your library", PET]
        );
        assert_eq!(t.life(P0), 20);
        assert_eq!(t.library_size(P0), library - usize::from(k == 0));
        assert_eq!(t.in_exile("Hill Giant"), k == 0, "{top:?}");
        assert_eq!(left(&t, "Blood Pet"), usize::from(k == 0));
    }
}

// --- What one mana ability takes is what another taps, needs or counts ----------------------------

#[test]
fn a_creature_sacrificed_anyway_is_tapped_first() {
    cr!("601.2g", "605.3a");
    interp!("automatic-mana-payment");
    // "{T}, Tap an untapped creature you control: Add one mana of any color.": the Blood Pet that is
    // sacrificed for the other {B}, not the Memnite. There's no other payment.
    let mut t = main_phase(&["Springleaf Drum", "Memnite", "Blood Pet"]);
    assert_eq!(pay(&mut t, "{B}{B}", 0), [""; 0]);
    let memnite = t.named_on_battlefield("Memnite")[0];
    assert!(!t.obj_now(memnite).tapped);
    assert_eq!(left(&t, "Blood Pet"), 0);
    // For {B} alone, the Drum taps one or the other, or the Pet is sacrificed.
    let mut t = main_phase(&["Springleaf Drum", "Memnite", "Blood Pet"]);
    let options = pay(&mut t, "{B}", 0);
    assert_eq!(options, ["tap one of Blood Pet and Memnite", PET]);
    assert_eq!(left(&t, "Blood Pet"), 1);
}

#[test]
fn what_costs_nothing_is_tapped_for_anothers_mana() {
    cr!("601.2g", "605.3a");
    interp!("automatic-mana-payment");
    // "{T}, Tap an untapped permanent you control: Add one mana of any color.": the Memnite, not the
    // City of Brass, which deals its damage whatever it's tapped for.
    for k in [0, 1] {
        let mut t = main_phase(&["Gene Pollinator", "City of Brass", "Memnite"]);
        let each = pay(&mut t, "{G}", k);
        assert_eq!(each, ["tap one of City of Brass and Memnite", CITY]);
        assert_eq!(t.life(P0), 20 - k as i32);
        let memnite = t.named_on_battlefield("Memnite")[0];
        assert_eq!(t.obj_now(memnite).tapped, k == 0);
    }
    // With nothing else to tap, its damage is the price either way.
    let mut t = main_phase(&["Gene Pollinator", "City of Brass"]);
    assert_eq!(pay(&mut t, "{G}", 0), [""; 0]);
    assert_eq!(t.life(P0), 19);
}

#[test]
fn a_permanent_that_taps_itself_for_a_cost_is_named() {
    cr!("601.2g", "605.3a");
    interp!("automatic-mana-payment");
    // "Tap an untapped blue creature you control: Add {C}{C}. Spend this mana only to cast artifact
    // spells or activate abilities of artifacts.": Grand Architect itself, not for a {T} of its own.
    for k in [0, 1] {
        let mut t = main_phase(&["Grand Architect", "Ancient Tomb"]);
        let stone = t.hand(P0, "Mind Stone");
        t.answer(P0, DecisionKind::Payment, Answer::Index(k));
        t.cast(P0, stone).go();
        assert_eq!(
            options(&t),
            ["tap Grand Architect", "2 damage from Ancient Tomb"]
        );
        let architect = t.named_on_battlefield("Grand Architect")[0];
        assert_eq!(t.obj_now(architect).tapped, k == 0);
        assert_eq!(t.life(P0), 20 - 2 * k as i32);
    }
}

#[test]
fn the_player_chooses_the_evidence_collected_for_mana() {
    cr!("601.2g", "605.3a", "701.59a", "118.3");
    interp!("automatic-mana-payment");
    // "{T}, Collect evidence 3: Add one mana of any color.", with cards of mana value 4, 2, 1 and 1.
    let with = |board: &[&str], graveyard: &[&str]| {
        let mut t = main_phase(board);
        let cards: Vec<ObjectId> = graveyard.iter().map(|c| t.graveyard(P0, c)).collect();
        (t, cards)
    };
    let all = ["Hill Giant", "Grizzly Bears", "Shock", "Opt"];
    let left = |t: &TestGame| all.map(|c| t.in_graveyard(P0, c));
    let [caves, evidence] = [CAVES, "collect evidence 3"];
    let (mut t, _) = with(&["Cryptex", "Caves of Koilos"], &all);
    assert_eq!(pay(&mut t, "{B}", 0), [caves, evidence]);
    assert_eq!((t.life(P0), left(&t)), (19, [true; 4]));
    // By default the fewest cards; otherwise those chosen, but not too few.
    let chosen: [(&[usize], [bool; 4]); 4] = [
        (&[], [false, true, true, true]),
        (&[1, 2], [true, false, false, true]),
        (&[1, 2, 3], [true, false, false, false]),
        (&[2, 3], [false, true, true, true]),
    ];
    for (which, after) in chosen {
        let (mut t, cards) = with(&["Cryptex", "Caves of Koilos"], &all);
        if !which.is_empty() {
            let which: Vec<Entity> = which.iter().map(|i| cards[*i].into()).collect();
            t.answer_choose(P0, &which);
        }
        assert_eq!(pay(&mut t, "{B}", 1), [caves, evidence]);
        assert_eq!((t.life(P0), left(&t)), (20, after), "{which:?}");
    }
    // Where it takes all of them, they're named, and there's nothing to choose.
    let few = ["Grizzly Bears", "Shock"];
    let (mut t, _) = with(&["Cryptex", "Caves of Koilos"], &few);
    let named = "exile Grizzly Bears from your graveyard and exile Shock from your graveyard";
    assert_eq!(pay(&mut t, "{B}", 1), [caves, named]);
    assert_eq!(left(&t), [false; 4]);
    let chose = |(_, d): &(PlayerId, Decision)| matches!(d, Decision::ChooseEntities { .. });
    assert!(!t.asked().iter().any(chose));
    // Molt Tender, "{T}, Exile a card from your graveyard: Add one mana of any color.", needs one
    // of them: any that's left.
    let both = ["Cryptex", "Molt Tender"];
    let chosen: [(&[usize], [bool; 4]); 3] = [
        (&[1, 2], [true, false, false, false]),
        (&[0], [false, false, true, true]),
        // (That would leave none.)
        (&[0, 1, 2, 3], [false, false, true, true]),
    ];
    for (which, after) in chosen {
        let (mut t, cards) = with(&both, &all);
        let which: Vec<Entity> = which.iter().map(|i| cards[*i].into()).collect();
        t.answer_choose(P0, &which);
        t.answer_choose(P0, &[cards[if after[0] { 3 } else { 1 }].into()]);
        assert_eq!(pay(&mut t, "{B}{B}", 0), [""; 0]);
        assert_eq!(left(&t), after, "{which:?}");
    }
}

#[test]
fn a_card_that_the_payment_puts_there_is_among_those_exiled() {
    cr!("601.2g", "605.3a", "118.3");
    interp!("automatic-mana-payment");
    // Gemstone Mine's last counter: "If there are no mining counters on this land, sacrifice it."
    // Molt Tender, "{T}, Exile a card from your graveyard: Add one mana of any color.", may exile it.
    let last = "remove a mining counter from Gemstone Mine, sacrifice Gemstone Mine,";
    for k in [0, 1, 2] {
        let mut t = main_phase(&["Molt Tender", "Caves of Koilos"]);
        let mine = t.battlefield(P0, "Gemstone Mine");
        let counters = &mut t.g.objects[mine.0 as usize].counters;
        counters.insert("mining".into(), 1);
        t.g.recompute();
        t.graveyard(P0, "Shock");
        let mut each = pay(&mut t, "{B}{B}", k);
        let chosen = each[k].clone();
        each.sort();
        assert_eq!(
            each,
            [
                "1 damage from Caves of Koilos and exile Shock from your graveyard".to_string(),
                "1 damage from Caves of Koilos, remove a mining counter from Gemstone Mine, and \
                 sacrifice Gemstone Mine"
                    .to_string(),
                format!("{last} and exile a card from your graveyard"),
            ]
        );
        assert_eq!(t.life(P0), 20 - i32::from(chosen.contains("damage")));
        let gone = left(&t, "Gemstone Mine") == 0;
        assert_eq!(gone, chosen.contains("sacrifice"));
        let exiled = t.in_exile("Gemstone Mine") || t.in_exile("Shock");
        assert_eq!(exiled, chosen.contains("exile"));
    }
}

#[test]
fn what_is_sacrificed_for_its_card_to_be_exiled_is_named() {
    cr!("601.2g", "601.2h", "605.3a", "118.3");
    interp!("automatic-mana-payment", "default-cost-helpers");
    // "As an additional cost to cast this spell, exile a creature card from your graveyard.", {2}{B}:
    // Blood Pet makes the {B} itself, or Phyrexian Altar with the Memnite or the Pet.
    for k in [0, 1] {
        let board = [
            "Wastes",
            "Wastes",
            "Phyrexian Altar",
            "Memnite",
            "Blood Pet",
        ];
        let mut t = main_phase(&board);
        let giant = t.battlefield(P1, "Hill Giant");
        let lunge = t.hand(P0, "Corpse Lunge");
        t.answer(P0, DecisionKind::Payment, Answer::Index(k));
        t.cast(P0, lunge).target(giant).go();
        assert_eq!(options(&t), [PET, "sacrifice Memnite"], "{}", t.dump_log());
        let [gone, there] = match k {
            0 => ["Blood Pet", "Memnite"],
            _ => ["Memnite", "Blood Pet"],
        };
        assert_eq!((left(&t, gone), left(&t, there)), (0, 1));
        assert!(t.in_exile(gone));
        t.resolve_all();
        assert_eq!(t.obj_now(giant).damage, 1);
    }
}

#[test]
fn more_may_be_sacrificed_for_a_card_to_be_exiled_than_the_fewest() {
    cr!("601.2g", "601.2h", "605.3a", "118.3");
    interp!("automatic-mana-payment", "default-cost-helpers");
    // Underworld Breach: "The escape cost is equal to the card's mana cost plus exile three other
    // cards from your graveyard." Two are there, and the third is one sacrificed for its mana:
    // "Sacrifice this creature: Add {B}{B}." (Blood Vassal), or two Lotus Petals.
    let escaping = |card: &str, sources: &[&str], life: i32, k: Option<usize>| {
        let mut t = main_phase(sources);
        t.battlefield(P0, "Underworld Breach");
        let theirs = t.battlefield(P1, "Hill Giant");
        let card = t.graveyard(P0, card);
        t.graveyard(P0, "Forest");
        t.graveyard(P0, "Forest");
        t.g.players[P0.idx()].life = life;
        if let Some(k) = k {
            t.answer(P0, DecisionKind::Payment, Answer::Index(k));
        }
        let escape = CastMethod::Keyword(KeywordKind::Escape);
        let mut cast = t.cast(P0, card).method(escape);
        if sources.contains(&"Blood Pet") {
            cast = cast.target(theirs);
        }
        cast.go();
        t
    };
    // Night's Whisper ({1}{B}). The Petals, which are made for their mana, are the default.
    let vassal = "sacrifice Blood Vassal";
    for k in [None, Some(0), Some(1)] {
        let board = ["Blood Vassal", "Lotus Petal", "Lotus Petal"];
        let t = escaping("Night's Whisper", &board, 20, k);
        assert_eq!(options(&t), ["sacrifice 2 × Lotus Petal", vassal]);
        let there = match k {
            Some(1) => (0, 2),
            _ => (1, 0),
        };
        assert_eq!((left(&t, "Blood Vassal"), left(&t, "Lotus Petal")), there);
    }
    // Dismember ({1}{B/P}{B/P}) at 2 life: only one creature needs to be sacrificed, but its
    // caster would then die of the life they pay.
    let both = "sacrifice Blood Pet and sacrifice Blood Vassal".to_string();
    for k in [None, Some(1)] {
        let t = escaping("Dismember", &["Blood Vassal", "Blood Pet"], 2, k);
        let fatal = format!("pay 2 life and {vassal}");
        assert_eq!(options(&t), [both.clone(), fatal]);
        assert_eq!(
            (left(&t, "Blood Vassal"), t.life(P0)),
            (0, 2 - 2 * k.map_or(0, |_| 1))
        );
    }
}

#[test]
fn a_permanent_sacrificed_for_its_mana_and_exiled_for_delve_is_a_payment() {
    cr!("601.2g", "601.2h", "605.3a", "702.66a");
    interp!("automatic-mana-payment", "default-cost-helpers");
    // Gurmag Angler ({6}{B}) with three Mana Confluences and Blood Vassal ("Sacrifice this creature:
    // Add {B}{B}."). With four Wastes, three mana are missing: 3 life, or the Vassal's two and its
    // card, which costs no life.
    let angler = |wastes: usize, more: &[&str], graveyard: &[&str], k: usize| {
        let mut t = main_phase(&["Mana Confluence"; 3]);
        t.lands(P0, "Wastes", wastes);
        t.battlefield(P0, "Blood Vassal");
        for name in more {
            t.battlefield(P0, name);
        }
        for name in graveyard {
            t.graveyard(P0, name);
        }
        t.answer(P0, DecisionKind::Payment, Answer::Index(k));
        let angler = t.hand(P0, "Gurmag Angler");
        t.cast(P0, angler).go();
        t
    };
    let vassal = "sacrifice Blood Vassal";
    for k in [0, 1] {
        let t = angler(4, &[], &[], k);
        assert_eq!(options(&t), ["pay 3 life", vassal]);
        assert_eq!(t.life(P0), if k == 0 { 17 } else { 20 });
        assert_eq!(t.in_exile("Blood Vassal"), k == 1);
        assert_eq!(left(&t, "Blood Vassal"), 1 - k);
    }
    // A card that's in the graveyard already pays one of them either way.
    for k in [0, 1] {
        let t = angler(4, &[], &["Shock"], k);
        assert_eq!(options(&t), ["pay 2 life", vassal]);
        assert_eq!(t.life(P0), if k == 0 { 18 } else { 20 });
        assert!(t.in_exile("Shock"));
    }
    // Lotus Petal's mana and card pay two.
    for k in [0, 1, 2] {
        let t = angler(3, &["Lotus Petal"], &["Shock"], k);
        let petal = format!("pay 1 life and {PETAL}");
        assert_eq!(options(&t), [&petal, "pay 3 life", vassal]);
        assert_eq!(t.life(P0), [19, 17, 20][k]);
        let gone = [left(&t, "Lotus Petal"), left(&t, "Blood Vassal")];
        assert_eq!(gone, [[0, 1], [1, 1], [1, 0]][k]);
    }
    // Nothing is asked where lands and the cards there pay for all of it.
    let t = angler(6, &["Swamp"], &[], 0);
    assert_eq!(options(&t), [""; 0]);
    assert_eq!((left(&t, "Blood Vassal"), t.life(P0)), (1, 20));
}

#[test]
fn a_mana_abilitys_own_cost_is_paid_for_as_it_was_planned() {
    cr!("601.2g", "605.3a", "605.3b");
    interp!("automatic-mana-payment");
    // {R}{G}: "{1}: Add {R}, {W}, or {B}.", "{G}: Add one mana of any color.", "{1}, Sacrifice this
    // creature: Add {W}{U}{B}.", City of Brass and "Sacrifice a creature: Add one mana of any
    // color.": every payment costs just what's said, though it could be made in other ways.
    let board = [
        "Mardu Devotee",
        "Orochi Leafcaller",
        "Dromar's Attendant",
        "Phyrexian Altar",
        "City of Brass",
    ];
    let creatures = |t: &TestGame| board.iter().take(3).map(|c| left(t, c)).sum::<usize>();
    let n = pay(&mut main_phase(&board), "{R}{G}", 0).len();
    assert!(n > 1);
    for k in 0..n {
        let mut t = main_phase(&board);
        let options = pay(&mut t, "{R}{G}", k);
        let chosen = &options[k];
        let damage = u32::from(chosen.contains(CITY));
        assert_eq!(t.life(P0), 20 - damage as i32, "{chosen}");
        let given_up = 3 - creatures(&t);
        let told = match () {
            _ if chosen.contains("sacrifice 2 of") => 2,
            _ => chosen.matches("sacrifice ").count(),
        };
        assert_eq!(given_up, told, "{chosen}: {}", t.dump_log());
    }
}

// --- What's taken of a permanent that stays ---------------------------------------------------------

#[test]
fn what_stays_pays_before_what_is_used_up_for_its_mana() {
    cr!("601.2g", "605.3a");
    interp!("what-stays-pays-before-a-treasure");
    let with = |board: &[&str], counters: u32, k: usize| {
        let mut t = main_phase(board);
        t.battlefield(P0, "Lotus Petal");
        if let [mine, ..] = t.named_on_battlefield("Gemstone Mine")[..] {
            let of = &mut t.g.objects[mine.0 as usize].counters;
            of.insert("mining".into(), counters);
        }
        t.g.players[P0.idx()].counters.insert("energy".into(), 1);
        let options = pay(&mut t, "{W}", k);
        (options, left(&t, "Lotus Petal"))
    };
    for (board, what) in [
        // "{T}, Remove a mining counter from this land: Add one mana of any color. If there are no
        // mining counters on this land, sacrifice it."
        (
            &["Gemstone Mine"][..],
            "remove a mining counter from Gemstone Mine",
        ),
        // "{T}, Pay {E}: Add one mana of any color."
        (&["Aether Hub"], "pay 1 energy"),
        // "{T}, Tap an untapped creature you control: Add one mana of any color."
        (&["Springleaf Drum", "Memnite"], "tap Memnite"),
        // "{T}: Add {W} or {U}. This land doesn't untap during your next untap step."
        (
            &["Thalakos Lowlands"],
            "leave Thalakos Lowlands tapped in your next untap step",
        ),
        // "{T}: Add one mana of any color. During your next untap step, as you untap your
        // permanents, return this land to its owner's hand."
        (
            &["Undiscovered Paradise"],
            "return Undiscovered Paradise to its owner's hand in your next untap step",
        ),
    ] {
        for k in [0, 1] {
            assert_eq!(with(board, 2, k), (vec![what.into(), PETAL.into()], 1 - k));
        }
    }
    // The last counter takes the land with it; and Rainbow Vale goes to an opponent ("An opponent
    // gains control of this land at the beginning of the next end step."). Those come after damage.
    let last = "remove a mining counter from Gemstone Mine and sacrifice Gemstone Mine";
    let given = "give an opponent Rainbow Vale at the beginning of the next end step";
    for (land, what) in [("Gemstone Mine", last), ("Rainbow Vale", given)] {
        let (options, _) = with(&[land, "Caves of Koilos"], 1, 0);
        assert_eq!(options, [PETAL, CAVES, what]);
    }
}

#[test]
fn a_land_that_wont_untap_is_a_price() {
    cr!("601.2g", "502.3", "605.3a");
    interp!(
        "automatic-mana-payment",
        "what-stays-pays-before-a-treasure"
    );
    for land in ["Thalakos Lowlands", "Veldt"] {
        let kept = format!("leave {land} tapped in your next untap step");
        // A Plains does without.
        let mut t = main_phase(&[land, "Plains"]);
        assert_eq!(pay(&mut t, "{W}", 0), [""; 0], "{land}");
        let id = t.named_on_battlefield(land)[0];
        assert!(!t.obj_now(id).tapped, "{land}");
        for k in [0, 1] {
            let mut t = main_phase(&[land, "Caves of Koilos"]);
            let id = t.named_on_battlefield(land)[0];
            assert_eq!(pay(&mut t, "{W}", k), [&kept, CAVES]);
            assert_eq!(t.life(P0), 20 - k as i32);
            t.advance_to(P1, Step::Upkeep);
            t.advance_to(P0, Step::Upkeep);
            t.resolve_all();
            assert_eq!(t.obj_now(id).tapped, k == 0, "{land}");
            t.advance_to(P1, Step::Upkeep);
            t.advance_to(P0, Step::Upkeep);
            assert!(!t.obj_now(id).tapped, "{land}");
        }
    }
    // Its {C} is free.
    let mut t = main_phase(&["Thalakos Lowlands", "Blood Pet"]);
    assert_eq!(pay(&mut t, "{1}", 0), [""; 0]);
    assert_eq!(left(&t, "Blood Pet"), 1);
}

#[test]
fn a_permanent_that_doesnt_untap_is_a_price() {
    cr!("601.2g", "502.3", "605.3a");
    interp!(
        "automatic-mana-payment",
        "what-stays-pays-before-a-treasure"
    );
    let kept = |name: &str| format!("leave {name} tapped in your next untap step");
    // "This artifact doesn't untap during your untap step." "{T}: Add {C}{C}{C}." And "This land
    // doesn't untap during your untap step." "{T}: Add one mana of any color."
    for (name, cost, other, does) in [
        ("Mana Vault", "{1}", "Lotus Petal", "sacrifice Lotus Petal"),
        ("Forsaken City", "{W}", "Caves of Koilos", CAVES),
    ] {
        for k in [0, 1] {
            let mut t = main_phase(&[name, other]);
            let id = t.named_on_battlefield(name)[0];
            assert_eq!(pay(&mut t, cost, k), [&kept(name), does]);
            t.advance_to(P1, Step::Upkeep);
            t.advance_to(P0, Step::Upkeep);
            assert_eq!(t.obj_now(id).tapped, k == 0, "{name}");
        }
        // Lands that untap do without.
        let mut t = main_phase(&[name, "Plains", "Plains"]);
        let id = t.named_on_battlefield(name)[0];
        assert_eq!(pay(&mut t, cost, 0), [""; 0], "{name}");
        assert!(!t.obj_now(id).tapped, "{name}");
    }
    // "Nonbasic lands don't untap during their controllers' untap steps."
    let caves = format!("{CAVES} and {}", kept("Caves of Koilos"));
    for k in [0, 1] {
        let mut t = main_phase(&["Back to Basics", "Tundra", "Caves of Koilos"]);
        assert_eq!(pay(&mut t, "{W}", k), [kept("Tundra"), caves.clone()]);
        assert_eq!(t.life(P0), 20 - k as i32);
        t.advance_to(P1, Step::Upkeep);
        t.advance_to(P0, Step::Upkeep);
        let tapped = ["Tundra", "Caves of Koilos"].map(|name| {
            let id = t.named_on_battlefield(name)[0];
            t.obj_now(id).tapped
        });
        assert_eq!(tapped, [k == 0, k == 1]);
    }
}

#[test]
fn a_token_an_opponent_gets_is_a_price() {
    cr!("601.2g", "603.2", "605.3a");
    interp!(
        "automatic-mana-payment",
        "what-stays-pays-before-a-treasure"
    );
    // "Whenever you tap this land for mana, target opponent creates a 1/1 colorless Spirit creature
    // token."
    let token = "give an opponent a token for Forbidden Orchard";
    for (k, spirits, life) in [(0, 1, 20), (1, 0, 19)] {
        let mut t = main_phase(&["Forbidden Orchard", "Caves of Koilos"]);
        assert_eq!(pay(&mut t, "{W}", k), [token, CAVES]);
        assert_eq!((left(&t, "Spirit Token"), t.life(P0)), (spirits, life));
    }
    let mut t = main_phase(&["Forbidden Orchard", "Forbidden Orchard", "Lotus Petal"]);
    let two = "give an opponent 2 tokens for Forbidden Orchard";
    let one = format!("{token} and {PETAL}");
    assert_eq!(pay(&mut t, "{W}{W}", 0), [two, &one]);
    assert_eq!(left(&t, "Spirit Token"), 2);
    // With "Nonbasic lands don't untap during their controllers' untap steps." both are said.
    let mut t = main_phase(&["Forbidden Orchard", "Lotus Petal", "Back to Basics"]);
    let stays = "leave Forbidden Orchard tapped in your next untap step";
    assert_eq!(
        pay(&mut t, "{W}", 0),
        [&format!("{token} and {stays}"), PETAL]
    );
    // A Plains does without.
    let mut t = main_phase(&["Forbidden Orchard", "Plains"]);
    assert_eq!(pay(&mut t, "{W}", 0), [""; 0]);
    assert_eq!(left(&t, "Spirit Token"), 0);
}

#[test]
fn what_triggers_as_a_land_is_tapped_does_to_it_is_a_price() {
    cr!("601.2g", "603.2", "605.3a", "502.3");
    interp!(
        "automatic-mana-payment",
        "what-stays-pays-before-a-treasure"
    );
    // "When enchanted land becomes tapped, destroy it." A land is given up after 1 damage is taken.
    let enchanted = |name: &str, other: &str| {
        let mut t = main_phase(&["Swamp", other]);
        let aura = t.battlefield(P1, name);
        let land = t.named_on_battlefield("Swamp")[0];
        assert!(t.g.attach(aura, land.into()));
        t
    };
    let destroyed = "have Swamp destroyed";
    for k in [0, 1] {
        let mut t = enchanted("Blight", "Caves of Koilos");
        assert_eq!(pay(&mut t, "{B}", k), [CAVES, destroyed]);
        assert_eq!((left(&t, "Swamp"), t.life(P0)), (1 - k, 19 + k as i32));
    }
    // It isn't there to stay tapped for Vorinclex ("... that land doesn't untap ...").
    let mut t = enchanted("Blight", "Lotus Petal");
    t.battlefield(P1, "Vorinclex, Voice of Hunger");
    assert_eq!(pay(&mut t, "{B}", 0), [PETAL, destroyed]);
    // "When enchanted land becomes tapped, destroy it and this Aura deals 1 damage to that land's
    // controller. ..."
    for k in [0, 1] {
        let mut t = enchanted("Steam Vines", "Lotus Petal");
        let both = format!("1 damage from Steam Vines and {destroyed}");
        assert_eq!(pay(&mut t, "{B}", k), [PETAL, &both]);
        assert_eq!((left(&t, "Swamp"), t.life(P0)), (1 - k, 20 - k as i32));
    }
    // "Whenever a player taps a land for mana, if it's not that player's turn, destroy that land."
    for (active, each) in [(P0, vec![]), (P1, vec![PETAL, destroyed])] {
        let mut t = main_phase(&["Swamp", "Lotus Petal", "Price of Glory"]);
        t.set_step(active, Step::PrecombatMain);
        assert_eq!(pay(&mut t, "{B}", 0), each);
        assert_eq!(left(&t, "Swamp"), 1);
    }
    // "Whenever an opponent taps a land for mana, that land doesn't untap during its controller's
    // next untap step."
    for (k, tapped) in [(0, true), (1, false)] {
        let mut t = main_phase(&["Swamp", "Lotus Petal"]);
        t.battlefield(P1, "Vorinclex, Voice of Hunger");
        let stays = "leave Swamp tapped in your next untap step";
        assert_eq!(pay(&mut t, "{B}", k), [stays, PETAL]);
        t.advance_to(P1, Step::Upkeep);
        t.advance_to(P0, Step::Upkeep);
        let swamp = t.named_on_battlefield("Swamp")[0];
        assert_eq!(t.obj_now(swamp).tapped, tapped);
    }
}

#[test]
fn a_land_that_is_returned_or_given_away_is_a_price() {
    cr!("601.2g", "605.3a", "502.3", "603.7a");
    interp!(
        "automatic-mana-payment",
        "what-stays-pays-before-a-treasure"
    );
    // "During your next untap step, as you untap your permanents, return this land to its owner's
    // hand."
    let returned = "return Undiscovered Paradise to its owner's hand in your next untap step";
    for k in [0, 1] {
        let mut t = main_phase(&["Undiscovered Paradise", "Caves of Koilos"]);
        assert_eq!(pay(&mut t, "{W}", k), [returned, CAVES]);
        t.advance_to(P1, Step::Upkeep);
        t.advance_to(P0, Step::Upkeep);
        assert_eq!(left(&t, "Undiscovered Paradise"), k);
        assert_eq!(t.in_hand(P0, "Undiscovered Paradise"), k == 0);
    }
    // "An opponent gains control of this land at the beginning of the next end step."
    let given = "give an opponent Rainbow Vale at the beginning of the next end step";
    for k in [0, 1] {
        let mut t = main_phase(&["Rainbow Vale", "Caves of Koilos"]);
        assert_eq!(pay(&mut t, "{W}", k), [CAVES, given]);
        let vale = t.named_on_battlefield("Rainbow Vale")[0];
        t.advance_to(P1, Step::Upkeep);
        let controller = t.obj_now(vale).controller;
        assert_eq!(controller, if k == 1 { P1 } else { P0 });
    }
}

// --- How far others are looked for ----------------------------------------------------------------

#[test]
fn the_player_is_told_where_there_may_be_other_payments() {
    cr!("601.2g");
    interp!("payments-offered");
    let mut t = main_phase(&["Caves of Koilos", "Blood Pet"]);
    pay(&mut t, "{B}", 0);
    assert_eq!(questions(&t)[0].0, "Choose how to pay {B}");
    // Six creatures that differ, for {B}{B}{B}: twenty payments.
    let mut t = main_phase(&["Blood Pet"; 6]);
    for (n, pet) in t.named_on_battlefield("Blood Pet").into_iter().enumerate() {
        let counters = &mut t.g.objects[pet.0 as usize].counters;
        counters.insert("+1/+1".into(), n as u32);
    }
    t.g.dirty = true;
    t.g.recompute();
    pay(&mut t, "{B}{B}{B}", 0);
    let prompt = &questions(&t)[0].0;
    assert_eq!(
        *prompt,
        format!("Choose how to pay {{B}}{{B}}{{B}}{MAY_BE_OTHERS}")
    );
}

#[test]
fn no_more_creatures_are_sacrificed_than_waterbending_leaves_needed() {
    cr!("701.67a", "601.2g", "601.2h", "602.2b");
    interp!("default-cost-helpers", "helpers-pay-before-a-treasure");
    // "Waterbend {X}" for 24, with four Islands, ten Llanowar Elves, Thermopod ("Sacrifice a
    // creature: Add {R}.") and Katara: Thermopod, Katara and two Elves are tapped for {4}, the eight
    // other Elves tapped for {G} and then sacrificed for {R}. (Where only the numbers near the
    // greatest had been tried, nothing was tapped, and all ten Elves were sacrificed.)
    let mut t = main_phase(&["Island", "Island", "Island", "Island", "Thermopod"]);
    for _ in 0..10 {
        t.battlefield(P0, "Llanowar Elves");
    }
    let katara = t.battlefield(P0, "Katara, Water Tribe's Hope");
    t.settle();
    let elves = left(&t, "Llanowar Elves");
    t.answer(P0, DecisionKind::X, Answer::Number(24));
    t.activate(P0, katara, 0, &[]).unwrap();
    assert_eq!(elves - left(&t, "Llanowar Elves"), 8, "{}", t.dump_log());
    assert_eq!(left(&t, "Thermopod"), 1);
}

// --- Illegal actions ------------------------------------------------------------------------------

/// "As an additional cost to cast this spell, sacrifice a Dragon.", for {B}: with no Dragon it's
/// illegal once the mana is paid.
fn toll(t: &mut TestGame) -> ObjectId {
    let text = "As an additional cost to cast this spell, sacrifice a Dragon.\nYou gain 1 life.";
    let def = card_from_text("Dragon Toll", "{B}", "Instant", None, text);
    t.custom(P0, def, Zone::Hand(P0))
}

#[test]
fn an_illegal_cast_is_reversed_with_the_payment_chosen_for_it() {
    cr!("734.1", "734.2", "601.2g");
    interp!("automatic-mana-payment", "reversal-undoes-mana-abilities");
    for k in [0, 1] {
        let mut t = main_phase(&["Caves of Koilos", "Blood Pet"]);
        let caves = t.named_on_battlefield("Caves of Koilos")[0];
        let spell = toll(&mut t);
        t.answer(P0, DecisionKind::Payment, Answer::Index(k));
        assert!(t.cast(P0, spell).try_go().is_err());
        assert_eq!(options(&t), [CAVES, PET]);
        // Neither the damage nor the sacrifice happened, and there's no mana.
        assert_eq!((t.life(P0), left(&t, "Blood Pet")), (20, 1));
        assert!(!t.obj_now(caves).tapped);
        assert_eq!(t.g.player(P0).mana_pool.total(), 0);
        assert!(t.in_hand(P0, "Dragon Toll") && t.g.stack.is_empty());
        // The player takes another action, and is asked again for that.
        let bears = t.battlefield(P1, "Grizzly Bears");
        let disfigure = t.hand(P0, "Disfigure");
        t.answer(P0, DecisionKind::Payment, Answer::Index(1 - k));
        t.cast(P0, disfigure).target(bears).go();
        assert_eq!(questions(&t).len(), 2);
        assert_eq!(t.life(P0), 19 + (1 - k) as i32);
        assert_eq!(left(&t, "Blood Pet"), k);
    }
}

#[test]
fn a_mana_ability_that_drew_a_card_stays_as_it_was_chosen() {
    cr!("734.1", "605.3b", "601.2g");
    interp!("automatic-mana-payment", "reversal-undoes-mana-abilities");
    // "Whenever you tap a land for mana, add an additional {G} and draw a card.": a triggered mana
    // ability. What it triggered on can't be reversed, and is done again as it was, unasked.
    let mut t = main_phase(&["Caves of Koilos", "Blood Pet"]);
    let text = "Whenever you tap a land for mana, add an additional {G} and draw a card.";
    let insight = card_from_text("Fertile Insight", "{2}{G}", "Enchantment", None, text);
    t.custom(P0, insight, Zone::Battlefield);
    t.g.recompute();
    let spell = toll(&mut t);
    let hand = t.hand_size(P0);
    t.answer(P0, DecisionKind::Payment, Answer::Index(0));
    assert!(t.cast(P0, spell).try_go().is_err());
    assert_eq!(options(&t), [CAVES, PET]);
    assert_eq!((t.life(P0), left(&t, "Blood Pet")), (19, 1));
    assert_eq!(t.g.player(P0).mana_pool.total(), 2, "{}", t.dump_log());
    assert_eq!(t.hand_size(P0), hand + 1);
}
