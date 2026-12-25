//! Situations of RulesGuru's questions tagged "Unsupported answers" (docs/rulesguru/README.md), in
//! our own words: zone changes, spells, casting permissions and triggered abilities.

use crate::r_residue_counters_common::*;
use crate::r_s01_common::creatures;
use crate::r_s06_common::activate_containing;
use crate::r_s24_common::choose_creature_type;
use crate::r_s25_common::abilities_from;
use mtg_engine::decision::Answer;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

const FACE_DOWN: CastMethod = CastMethod::FaceDown(KeywordKind::Morph);

fn game() -> TestGame {
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t
}

#[test]
fn ingester_gets_nothing_from_a_vehicle_that_was_a_creature() {
    cr!("607.2a", "301.7a", "613.4c");
    rulesguru!(13);
    ruling!(
        "Phyrexian Ingester",
        "If the card in exile isn't a creature card"
    );
    supported("Phyrexian Ingester");
    // A crewed Smuggler's Copter (3/3) is a legal target, but the card in exile isn't a
    // creature card: "where X is the exiled creature card's power" finds none.
    let mut t = game();
    let copter = t.battlefield(P1, "Smuggler's Copter");
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.answer_choose(P1, &[obj(bears)]);
    activate_containing(&mut t, P1, copter, "").expect("crew");
    t.resolve_all();
    assert!(t.obj_now(copter).is_creature());
    t.answer_yes(P0, true);
    t.answer_targets(P0, &[obj(copter)]);
    let ingester = t.enter(P0, "Phyrexian Ingester");
    t.resolve_all();
    assert!(t.in_exile("Smuggler's Copter"));
    t.g.recompute();
    assert_eq!(t.pt(ingester), (3, 3));
}

#[test]
fn bioplasm_counts_only_the_card_this_attack_exiled() {
    cr!("608.2c", "607.2a");
    supported("Bioplasm");
    // "Whenever this creature attacks, exile the top card of your library. If it's a creature
    // card, this creature gets +X/+Y until end of turn, where X is the exiled creature card's
    // power and Y is its toughness.": the card this ability exiled, not those exiled by it in
    // earlier turns.
    let mut t = game();
    let bio = t.battlefield(P0, "Bioplasm");
    for (card, pt) in [
        ("Grizzly Bears", (6, 6)),
        ("Hill Giant", (7, 7)),
        ("Island", (4, 4)),
    ] {
        stack_library(&mut t, P0, &[card]);
        t.attack(&[(bio, Entity::Player(P1))], &[]);
        assert!(t.in_exile(card));
        t.g.recompute();
        assert_eq!(t.pt(bio), pt, "{card}");
        t.advance_to(P1, Step::Upkeep);
        t.advance_to(P0, Step::PrecombatMain);
    }
}

#[test]
fn a_borrowed_once_each_turn_ability_is_new_once_the_library_is_reordered() {
    cr!("401.6", "701.20d", "602.5b");
    rulesguru!(556);
    interp!("library-reorder-which-cards");
    supported("Skill Borrower");
    supported("Stalking Drone");
    // Skill Borrower has the abilities of the top card of its controller's library.
    // Sensei's Divining Top puts the same card back on top: it's a new object, and so is the
    // ability its "Activate only once each turn" restricts.
    let mut t = game();
    let borrower = t.battlefield(P0, "Skill Borrower");
    let top = t.battlefield(P0, "Sensei's Divining Top");
    let cards = stack_library(&mut t, P0, &["Stalking Drone", "Island", "Swamp"]);
    t.lands(P0, "Wastes", 4);
    activate_containing(&mut t, P0, borrower, "+1/+2").expect("the first time");
    t.resolve_all();
    assert_eq!(t.pt(borrower), (2, 5));
    assert!(activate_containing(&mut t, P0, borrower, "+1/+2").is_err());
    activate_containing(&mut t, P0, top, "top three cards").expect("the Top");
    t.answer(P0, DecisionKind::Order, Answer::Indices(vec![0, 1, 2]));
    t.resolve_all();
    let now = t.g.library_top(P0).unwrap();
    assert_eq!(t.obj_now(now).chars.name, "Stalking Drone");
    assert_eq!(t.g.current(cards[0]), now);
    activate_containing(&mut t, P0, borrower, "+1/+2").expect("again");
    t.resolve_all();
    assert_eq!(t.pt(borrower), (3, 7));
}

#[test]
fn an_exiled_card_put_into_a_graveyard_under_rest_in_peace_is_exiled_anew() {
    cr!("400.8", "122.2", "614.6");
    rulesguru!(3953);
    supported("Mairsil, the Pretender");
    supported("Pull from Eternity");
    // The card never reaches the graveyard: it's exiled again, a new object without its cage
    // counter, and Mairsil no longer has its ability.
    let mut t = game();
    let scroll = t.graveyard(P0, "Prodigal Sorcerer");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[obj(scroll)]);
    let mairsil = t.enter(P0, "Mairsil, the Pretender");
    t.resolve_all();
    let caged = t.g.current(scroll);
    assert_eq!(t.zone(caged), Zone::Exile);
    assert_eq!(t.counters(caged, "cage"), 1);
    let has_ping = |t: &mut TestGame| {
        ability_texts(t, mairsil)
            .iter()
            .any(|x| x.contains("deals 1 damage"))
    };
    assert!(has_ping(&mut t));
    t.battlefield(P0, "Rest in Peace");
    cast_new(&mut t, P1, "Pull from Eternity", &[obj(caged)]);
    t.resolve_all();
    assert!(!t.is_live(caged));
    let again = t.g.current(caged);
    assert_ne!(again, caged);
    assert_eq!(t.zone(again), Zone::Exile);
    assert_eq!(t.counters(again, "cage"), 0);
    assert!(!has_ping(&mut t));
}

#[test]
fn collected_company_cant_put_creatures_in_past_grafdiggers_cage() {
    cr!("101.2", "614.17d", "608.2d");
    rulesguru!(1251);
    supported("Collected Company");
    supported("Grafdigger's Cage");
    let mut t = game();
    t.battlefield(P0, "Grafdigger's Cage");
    let six = [
        "Birds of Paradise",
        "Birds of Paradise",
        "Island",
        "Swamp",
        "Forest",
        "Plains",
    ];
    let cards = stack_library(&mut t, P0, &six);
    let size = t.library_size(P0);
    t.answer_choose(P0, &[obj(cards[0]), obj(cards[1])]);
    cast_new(&mut t, P0, "Collected Company", &[]);
    t.resolve_all();
    assert!(creatures(&t, P0).is_empty());
    // All six are on the bottom.
    assert_eq!(t.library_size(P0), size);
    let lib = &t.g.player(P0).library;
    let names = |ids: &[ObjectId]| {
        let mut v: Vec<String> = ids
            .iter()
            .map(|o| t.obj(*o).chars.name.to_string())
            .collect();
        v.sort();
        v
    };
    let mut want: Vec<String> = six.iter().map(|s| s.to_string()).collect();
    want.sort();
    let front = names(&lib[..6]);
    let back = names(&lib[lib.len() - 6..]);
    assert!((front == want) != (back == want), "{front:?} {back:?}");
    let top = t.g.library_top(P0).unwrap();
    assert!(!cards.iter().any(|c| t.g.current(*c) == top));
}

#[test]
fn two_gravebane_zombies_dying_together_go_on_top_in_the_order_their_owner_chooses() {
    cr!("401.4", "614.6", "704.3");
    rulesguru!(2139);
    supported("Gravebane Zombie");
    let mut tops = Vec::new();
    for first in [0, 1] {
        let mut t = game();
        let z = [
            t.battlefield(P0, "Gravebane Zombie"),
            t.battlefield(P0, "Gravebane Zombie"),
        ];
        let size = t.library_size(P0);
        let from = t.asked().len();
        t.answer(
            P0,
            DecisionKind::Order,
            Answer::Indices(vec![first, 1 - first]),
        );
        cast_new(&mut t, P0, "Infest", &[]);
        t.resolve_all();
        assert_eq!(t.library_size(P0), size + 2);
        assert!(!t.in_graveyard(P0, "Gravebane Zombie"));
        let top = t.g.library_top(P0).unwrap();
        assert_eq!(top, t.g.current(top));
        tops.push(z.iter().position(|x| t.g.current(*x) == top).unwrap());
        assert!(
            asked_since(&t, from)
                .iter()
                .any(|(p, d)| *p == P0
                    && matches!(d, mtg_engine::decision::Decision::Order { .. })),
            "their owner puts them in any order"
        );
    }
    assert_ne!(tops[0], tops[1], "either can be on top");
}

#[test]
fn remand_on_a_spell_guile_exiles_doesnt_return_it_to_its_owners_hand() {
    cr!("616.1", "616.1g", "614.1a", "701.6a");
    rulesguru!(745);
    ruling!(
        "Guile",
        "A spell exiled this way was never actually countered."
    );
    supported("Guile");
    supported("Remand");
    // Guile's effect replaces the countering; Remand's replaces where a spell "countered this
    // way" is put, an event contained in the countering. Guile's applies first, and nothing is
    // countered.
    let mut t = game();
    t.battlefield(P0, "Guile");
    let shock = cast_new(&mut t, P1, "Shock", &[Entity::Player(P0)]);
    let hand = t.hand_size(P0);
    let from = t.asked().len();
    t.answer_yes(P0, false);
    cast_new(&mut t, P0, "Remand", &[obj(shock)]);
    t.resolve_all();
    assert!(t.in_exile("Shock"));
    assert!(!t.in_hand(P1, "Shock") && !t.in_graveyard(P1, "Shock"));
    assert!(replacement_choices(&t, from).is_empty());
    assert_eq!(t.life(P0), 20);
    assert_eq!(t.hand_size(P0), hand + 1, "Remand's controller still draws");
}

#[test]
fn a_land_with_morph_is_cast_from_the_graveyard_as_a_knight_spell() {
    cr!("601.3e", "702.37c", "708.4");
    rulesguru!(970);
    supported("Haakon, Stromgald Scourge");
    supported("Conspiracy");
    supported("Zoetic Cavern");
    // The face-down spell is a creature spell, a Knight under Conspiracy: Haakon's "you may cast
    // Knight spells from your graveyard" allows it.
    for conspiracy in [true, false] {
        let mut t = game();
        t.battlefield(P0, "Haakon, Stromgald Scourge");
        if conspiracy {
            choose_creature_type(&mut t, P0, "Knight");
            t.enter(P0, "Conspiracy");
        }
        t.lands(P0, "Swamp", 3);
        let cavern = t.graveyard(P0, "Zoetic Cavern");
        t.g.recompute();
        let cast = t.cast(P0, cavern).method(FACE_DOWN).try_go();
        assert_eq!(cast.is_ok(), conspiracy);
        if conspiracy {
            t.resolve_all();
            let now = t.g.current(cavern);
            assert!(t.on_battlefield(now) && t.obj_now(now).face_down);
            assert_eq!(t.pt(now), (2, 2));
        }
    }
}

#[test]
fn a_card_cast_face_down_from_a_graveyard_leaves_it_as_a_creature_card() {
    cr!("702.37c", "708.4", "603.10a", "601.2a");
    rulesguru!(1666);
    supported("Erebos's Titan");
    supported("Karador, Ghost Chieftain");
    supported("Gift of Doom");
    // Gift of Doom (an Aura with morph) is turned face down before it's moved to the stack: what
    // leaves the graveyard is a 2/2 creature card, and Erebos's Titan triggers.
    let mut t = game();
    let titan = t.graveyard(P1, "Erebos's Titan");
    t.hand(P1, "Island");
    t.battlefield(P0, "Karador, Ghost Chieftain");
    t.lands(P0, "Swamp", 5);
    let gift = t.graveyard(P0, "Gift of Doom");
    t.cast(P0, gift).method(FACE_DOWN).go();
    t.settle();
    assert_eq!(abilities_from(&t, titan).len(), 1);
    t.answer_yes(P1, true);
    t.resolve();
    assert!(t.in_hand(P1, "Erebos's Titan"));
}

#[test]
fn casting_a_noncreature_card_face_up_from_a_graveyard_isnt_a_creature_card_leaving_it() {
    cr!("603.10a", "601.2a");
    supported("Erebos's Titan");
    let mut t = game();
    let titan = t.graveyard(P1, "Erebos's Titan");
    t.hand(P1, "Island");
    t.lands(P0, "Island", 5);
    let think = t.graveyard(P0, "Think Twice");
    t.cast(P0, think)
        .method(CastMethod::Keyword(KeywordKind::Flashback))
        .go();
    t.settle();
    assert!(abilities_from(&t, titan).is_empty());
}

#[test]
fn a_vote_nobody_can_cast_doesnt_trigger_when_players_finish_voting() {
    cr!("101.3", "701.38a");
    rulesguru!(1955);
    supported("Grudge Keeper");
    supported("Council's Judgment");
    // "each player votes for a nonland permanent you don't control": there is none, so no
    // player votes and "Whenever players finish voting" doesn't happen.
    for giant in [false, true] {
        let mut t = game();
        let keeper = t.battlefield(P0, "Grudge Keeper");
        t.battlefield(P1, "Island");
        if giant {
            t.battlefield(P1, "Hill Giant");
        }
        cast_new(&mut t, P0, "Council's Judgment", &[]);
        t.resolve();
        assert_eq!(abilities_from(&t, keeper).len(), usize::from(giant));
        assert_eq!(t.in_exile("Hill Giant"), giant);
    }
}

#[test]
fn players_who_vote_for_up_to_one_of_nothing_have_finished_voting() {
    cr!("701.38a", "608.2c");
    ruling!(
        "Vault 11: Voter's Dilemma",
        "trigger once all players have voted or once all secret votes are revealed"
    );
    supported("Vault 11: Voter's Dilemma");
    supported("Model of Unity");
    // "Each player secretly votes for up to one creature, then those votes are revealed.": voting
    // for none is one of the votes offered, with or without a creature to vote for.
    for bears in [false, true] {
        let mut t = game();
        let model = t.battlefield(P0, "Model of Unity");
        if bears {
            t.battlefield(P1, "Grizzly Bears");
        }
        let saga = t.battlefield(P0, "Vault 11: Voter's Dilemma");
        t.g.objects[saga.0 as usize]
            .counters
            .insert("lore".into(), 1);
        t.answer_choose(P0, &[]);
        t.answer_choose(P1, &[]);
        t.g.add_counters(obj(saga), "lore", 1, None);
        t.settle();
        t.resolve();
        assert_eq!(abilities_from(&t, model).len(), 1, "{bears}");
    }
}

#[test]
fn discarding_two_lands_as_one_cost_is_one_event_for_gitrog() {
    cr!("603.2c", "601.2h", "602.2b");
    rulesguru!(3002);
    ruling!(
        "The Gitrog Monster",
        "If multiple land cards are put into your graveyard at once, The Gitrog Monster's last ability triggers only once."
    );
    supported("The Gitrog Monster");
    supported("Fae of Wishes // Granted");
    let mut t = game();
    let gitrog = t.battlefield(P0, "The Gitrog Monster");
    let fae = t.battlefield(P0, "Fae of Wishes // Granted");
    t.lands(P0, "Island", 2);
    let a = t.hand(P0, "Forest");
    let b = t.hand(P0, "Swamp");
    t.answer_choose(P0, &[obj(a), obj(b)]);
    activate_containing(&mut t, P0, fae, "Discard two cards").expect("activated");
    t.settle();
    assert!(t.in_graveyard(P0, "Forest") && t.in_graveyard(P0, "Swamp"));
    assert_eq!(abilities_from(&t, gitrog).len(), 1);
    t.resolve_all();
    // One card drawn, and the Fae returned.
    assert_eq!(t.hand_size(P0), 2);
}

#[test]
fn kira_counters_the_targeting_ability_put_on_the_stack_first() {
    cr!("603.3b", "603.3d");
    rulesguru!(921);
    interp!("triggers-put-on-the-stack-one-after-another");
    supported("Kira, Great Glass-Spinner");
    supported("Afiya Grove");
    supported("Evolutionary Escalation");
    // Two of the active player's own upkeep triggers target Kira. They're put on the stack one
    // after the other, in the order the player chooses; the first time Kira becomes a target
    // is when the first of them is.
    for first in ["Afiya Grove", "Evolutionary Escalation"] {
        let mut t = TestGame::new(2);
        let kira = t.battlefield(P0, "Kira, Great Glass-Spinner");
        let bears = t.battlefield(P1, "Grizzly Bears");
        let grove = t.enter(P0, "Afiya Grove");
        t.battlefield(P0, "Evolutionary Escalation");
        t.settle();
        assert_eq!(plus1(&t, grove), 3);
        // Two targets for the Escalation, one for the Grove.
        let order = |n: &str| {
            t.g.battlefield
                .iter()
                .position(|o| t.obj(*o).chars.name == n)
        };
        let grove_first_by_age = order("Afiya Grove") < order("Evolutionary Escalation");
        let want_grove = first == "Afiya Grove";
        t.advance_to(P0, Step::Upkeep);
        t.answer(
            P0,
            DecisionKind::Order,
            Answer::Indices(if want_grove == grove_first_by_age {
                vec![0, 1]
            } else {
                vec![1, 0]
            }),
        );
        if want_grove {
            t.answer_targets(P0, &[obj(kira)]);
            t.answer_targets(P0, &[obj(kira)]);
            t.answer_targets(P0, &[obj(bears)]);
        } else {
            t.answer_targets(P0, &[obj(kira)]);
            t.answer_targets(P0, &[obj(bears)]);
            t.answer_targets(P0, &[obj(kira)]);
        }
        t.settle();
        t.resolve_all();
        // The countered ability did nothing; the other one put its counters on Kira.
        let (on_kira, on_bears) = (plus1(&t, kira), plus1(&t, bears));
        if want_grove {
            assert_eq!((on_kira, on_bears, plus1(&t, grove)), (3, 3, 3), "{first}");
        } else {
            assert_eq!((on_kira, on_bears, plus1(&t, grove)), (1, 0, 2), "{first}");
        }
    }
}

#[test]
fn bottled_cloister_triggers_once_in_an_opposing_teams_upkeep() {
    cr!("805.4d", "603.2");
    rulesguru!(1614);
    supported("Bottled Cloister");
    // "At the beginning of each opponent's upkeep, exile all cards from your hand face down":
    // the opposing team's upkeep is one step, and nothing the ability does refers to that
    // player, so it triggers once.
    let mut t = two_headed_giant();
    let cloister = t.battlefield(P0, "Bottled Cloister");
    let card = t.hand(P0, "Grizzly Bears");
    t.advance_to_step(Step::Upkeep);
    t.advance_to(P2, Step::Upkeep);
    t.settle();
    assert_eq!(abilities_from(&t, cloister).len(), 1);
    t.resolve_all();
    assert_eq!(t.zone(t.g.current(card)), Zone::Exile);
}

#[test]
fn isochron_scepter_makes_no_copy_of_a_card_moved_out_of_exile_in_response() {
    cr!("607.2a", "608.2h", "707.12");
    rulesguru!(1348);
    ruling!(
        "Isochron Scepter",
        "On the other hand, if the imprinted card leaves the exile zone while the activated ability is on the stack, the copy can't be made."
    );
    supported("Isochron Scepter");
    supported("Cryptic Cruiser");
    // The imprinted card is moved to its owner's graveyard as a cost, in response.
    let mut t = game();
    let bolt = t.hand(P0, "Lightning Bolt");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[obj(bolt)]);
    let scepter = t.enter(P0, "Isochron Scepter");
    t.resolve_all();
    let exiled = t.g.current(bolt);
    assert_eq!(t.zone(exiled), Zone::Exile);
    t.lands(P0, "Wastes", 2);
    activate_containing(&mut t, P0, scepter, "copy the exiled card").expect("activated");
    let cruiser = t.battlefield(P1, "Cryptic Cruiser");
    t.lands(P1, "Island", 3);
    t.answer_choose(P1, &[obj(exiled)]);
    t.answer_targets(P1, &[obj(cruiser)]);
    activate_containing(&mut t, P1, cruiser, "Tap target creature").expect("the Cruiser");
    assert!(t.in_graveyard(P0, "Lightning Bolt"));
    t.answer_yes(P0, true);
    t.answer_yes(P0, true);
    t.answer_targets(P0, &[Entity::Player(P1)]);
    t.resolve_all();
    assert_eq!(t.life(P1), 20);
    assert!(t.g.history.spells_cast.is_empty());
}
