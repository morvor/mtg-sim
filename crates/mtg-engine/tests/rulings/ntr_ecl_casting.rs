//! Situations of the "Name the Rule" quiz on Lorwyn Eclipsed (docs/question-sets/README.md) in
//! our own words: casting spells, their costs, and where they go.

use crate::ntr_common::*;
use crate::r_s01_common::{attack_with, tokens, with_subtype};
use crate::r_s06_common::{activate_containing, attach_new};
use crate::r_s11_common::manifest_top;
use crate::r_s17_common::name_of;
use crate::r_s24_common::tapped;
use crate::rulesguru_common::*;
use crate::rulesguru_rg07_common::*;
use mtg_engine::decision::Answer;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

const EVOKE: CastMethod = CastMethod::Keyword(KeywordKind::Evoke);
const FERAL: &str = "Stormshriek Feral // Flush Out";

#[test]
fn a_creature_destroyed_before_its_colors_are_counted() {
    cr!("603.3b", "105.2", "105.2c", "608.2h", "601.2f");
    ruling!(
        "Kithkeeper",
        "The value of X is calculated only once, as Kithkeeper's first ability resolves."
    );
    question!("name-the-rule", "ecl-3");
    const DESTROYED: &str = "destroy that creature";
    let kithkin = |first: &'static str| {
        let mut t = game(&["Inversion Behemoth", "The Sibsig Ceremony", "Kithkeeper"]);
        t.battlefield(P0, "Inversion Behemoth");
        t.battlefield(P0, "The Sibsig Ceremony");
        resolves_first(&mut t, P0, &[first]);
        // {6}{W}, less {2}.
        sorcery(&mut t, P0, "Kithkeeper", "WCCCC", &[]);
        assert_eq!(waiting(&t), 2);
        t.resolve();
        let destroyed = t.in_graveyard(P0, "Kithkeeper");
        assert_eq!(destroyed, first == DESTROYED);
        t.resolve_all();
        assert_eq!(with_subtype(&t, P0, "Druid").len(), 1);
        with_subtype(&t, P0, "Kithkin").len()
    };
    // White and black; only black (the Zombie Druid adds nothing to it).
    assert_eq!(
        (kithkin("Kithkin creature token"), kithkin(DESTROYED)),
        (2, 1)
    );
}

#[test]
fn a_beheld_elf_that_stops_being_one() {
    cr!("701.4b", "601.2b", "601.2h", "608.2c", "205.1a");
    question!("name-the-rule", "ecl-6");
    for (found, enters) in [
        ("Llanowar Elves", true),
        ("Noggle Bandit", false),
        ("Grizzly Bears", false),
    ] {
        let mut t = game(&[
            "Dawn's Light Archer",
            "Celestial Reunion",
            "Noggle the Mind",
        ]);
        let archer = t.battlefield(P0, "Dawn's Light Archer");
        let elf = creature_token(&mut t, P0, "Elf", "BG", (2, 2));
        let card = t.library_top(P0, found);
        choose_option(&mut t, P0, &["Elf"]);
        let reunion = t.hand(P0, "Celestial Reunion");
        add_mana(&mut t, P0, "GCCCCC");
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[o(archer), o(elf)]);
        t.cast(P0, reunion).x(5).kicked(true).go();
        respond(&mut t, P1, "Noggle the Mind", "UC", &[o(archer)]);
        assert_eq!(types(&mut t, archer), "Creature — Noggle");
        t.answer_choose(P0, &[o(card)]);
        t.resolve_all();
        assert_eq!(t.on_battlefield(card), enters, "{found}");
        assert_eq!(t.in_hand(P0, found), !enters, "{found}");
    }
}

#[test]
fn creatures_tapped_for_convoke_are_sacrificed_for_the_same_spell() {
    cr!("601.2f", "601.2h", "702.51a", "118.8");
    ruling!(
        "Eirdu, Carrier of Dawn // Isilu, Carrier of Twilight",
        "Convoke applies after the total cost is calculated."
    );
    question!("name-the-rule", "ecl-7");
    let mut t = game(&[
        "Eirdu, Carrier of Dawn // Isilu, Carrier of Twilight",
        "Satoru, the Infiltrator",
        "Rottenmouth Viper",
    ]);
    let eirdu = t.battlefield(P0, "Eirdu, Carrier of Dawn // Isilu, Carrier of Twilight");
    let faeries = [0, 1].map(|_| creature_token(&mut t, P0, "Faerie", "UB", (1, 1)));
    let satoru = t.battlefield(P0, "Satoru, the Infiltrator");
    let viper = t.hand(P0, "Rottenmouth Viper");
    let three = [eirdu, faeries[0], faeries[1]].map(o);
    // Sacrificed to make it cost {3} less, and tapped to pay the {2}{B} left.
    t.answer_choose(P0, &three);
    t.answer_choose(P0, &three);
    t.cast(P0, viper).kicked(true).go();
    assert!(three.iter().all(|c| match c {
        Entity::Object(c) => !t.on_battlefield(*c),
        Entity::Player(_) => false,
    }));
    assert!(t.on_battlefield(satoru) && !tapped(&t, satoru));
    let hand = t.hand_size(P0);
    t.resolve();
    // No mana was spent to cast it: Satoru triggers too.
    assert_eq!(waiting(&t), 2);
    t.resolve_all();
    assert_eq!(t.hand_size(P0), hand + 1);
}

#[test]
fn a_nonland_card_cast_by_the_face_whose_mana_value_is_low_enough() {
    cr!("712.8b", "202.3", "119.3", "702.15b", "603.4");
    question!("name-the-rule", "ecl-11");
    const GWEN: &str = "Gwen Stacy // Ghost-Spider";
    // Gaining 3 more life allows the other face too.
    for more in [false, true] {
        let mut t = game(&[
            "Bre of Clan Stoutarm",
            "Feisty Spikeling",
            "Boros Charm",
            GWEN,
        ]);
        let bre = t.battlefield(P0, "Bre of Clan Stoutarm");
        let spikeling = t.battlefield(P0, "Feisty Spikeling");
        add_mana(&mut t, P0, "WC");
        activate_containing_at(&mut t, P0, bre, "lifelink", &[o(spikeling)]).unwrap();
        t.resolve_all();
        t.attack(&[(spikeling, P1.into())], &[]);
        assert_eq!((t.life(P0), t.life(P1)), (22, 18));
        let charm = t.hand(P1, "Boros Charm");
        add_mana(&mut t, P1, "RW");
        t.cast(P1, charm).modes(&[0]).target(P0).go();
        t.resolve_all();
        assert_eq!(t.life(P0), 18);
        if more {
            respond(&mut t, P0, "Revitalize", "WC", &[]);
        }
        t.library_top(P0, GWEN);
        t.advance_to(P0, Step::End);
        t.settle();
        assert_eq!(waiting(&t), 1);
        choose_option(&mut t, P0, &["Ghost-Spider"]);
        t.answer_yes(P0, true);
        t.resolve();
        // Without a way to cast Ghost-Spider, it's Gwen Stacy that's cast.
        let spell = *t.g.stack.last().expect("the card is cast");
        let name = if more { "Ghost-Spider" } else { "Gwen Stacy" };
        assert_eq!(name_of(&t, spell), name);
    }
}

#[test]
fn an_omen_that_would_be_exiled_with_a_dream_counter() {
    cr!("616.1", "721.3d", "608.2n");
    interp!("leaving-the-stack-exile-among-other-replacements");
    ruling!(
        "Goliath Daydreamer",
        "The spell will have all of its normal effects before being exiled."
    );
    question!("name-the-rule", "ecl-13");
    let mut ends = vec![];
    for pick in [0, 1] {
        let mut t = game(&["Goliath Daydreamer", FERAL]);
        t.battlefield(P0, "Goliath Daydreamer");
        let feral = t.hand(P0, FERAL);
        t.hand(P0, "Shock");
        add_mana(&mut t, P0, "RC");
        t.cast(P0, feral).method(CastMethod::Half(1)).go();
        t.settle();
        while waiting(&t) > 0 {
            t.resolve();
        }
        t.answer(P0, DecisionKind::Replacement, Answer::Index(pick));
        let from = t.asked().len();
        t.resolve_all();
        let offered = options_offered(&t, P0, from);
        assert_eq!(offered.iter().map(Vec::len).max(), Some(2));
        // Discarded one card and drew two.
        assert!(t.in_graveyard(P0, "Shock"));
        assert_eq!(t.hand_size(P0), 2);
        ends.push((t.zone(feral), t.counters(feral, "dream")));
    }
    ends.sort_by_key(|(_, dream)| *dream);
    assert_eq!(ends, [(Zone::Library(P0), 0), (Zone::Exile, 1)]);
}

#[test]
fn a_copied_card_cast_for_its_evoke_cost() {
    cr!("707.12", "118.9", "702.74a", "603.4", "603.6a");
    ruling!(
        "Emptiness",
        "Emptiness's first and second abilities check to see if at least two mana of the appropriate colors were spent to pay Emptiness's cost."
    );
    question!("name-the-rule", "ecl-14");
    let mut t = game(&[
        "Kaervek, the Punisher",
        "Emptiness",
        "Moonstone Harbinger",
        "Duress",
    ]);
    t.battlefield(P0, "Kaervek, the Punisher");
    let emptiness = t.graveyard(P0, "Emptiness");
    let harbinger = t.graveyard(P0, "Moonstone Harbinger");
    let duress = t.hand(P0, "Duress");
    cast_for(&mut t, P0, duress, "B", &[P1.into()]);
    t.answer_targets(P0, &[o(emptiness)]);
    t.settle();
    add_mana(&mut t, P0, "WW");
    choose_option(&mut t, P0, &["evoke"]);
    t.answer_yes(P0, true);
    let from = t.asked().len();
    t.resolve();
    assert_eq!((t.life(P0), t.stack_len()), (18, 2));
    // It isn't cast without paying anything.
    let ways = options_offered(&t, P0, from).concat();
    assert!(
        ways.iter().all(|w| !w.contains("without paying")),
        "{ways:?}"
    );
    t.answer_targets(P0, &[o(harbinger)]);
    t.resolve();
    assert_eq!(waiting(&t), 2);
    t.resolve_all();
    assert_eq!(tokens(&t, P0).len(), 0);
    assert!(t.in_exile("Emptiness"));
    // The life was lost before the Harbinger returned.
    assert!(t.on_battlefield(harbinger));
    assert_eq!(t.pt(harbinger), (1, 3));
}

#[test]
fn an_evoked_creature_returned_or_given_away_with_the_sacrifice_waiting() {
    cr!("702.74a", "603.3b", "608.2b", "701.21a");
    ruling!(
        "Emptiness",
        "If you pay the evoke cost, you can have the creature's own triggered ability or abilities resolve before the evoke triggered ability."
    );
    question!("name-the-rule", "ecl-4");
    let evoked = |first: &'static str| {
        let mut t = game(&["Stiltzkin, Moogle Merchant", "Flock Impostor", "Emptiness"]);
        let stiltzkin = t.battlefield(P0, "Stiltzkin, Moogle Merchant");
        let impostor = t.graveyard(P0, "Flock Impostor");
        let emptiness = t.hand(P0, "Emptiness");
        resolves_first(&mut t, P0, &[first]);
        add_mana(&mut t, P0, "WW");
        t.cast(P0, emptiness).method(EVOKE).go();
        t.answer_targets(P0, &[o(impostor)]);
        t.resolve();
        assert_eq!(waiting(&t), 2);
        (t, stiltzkin, emptiness)
    };
    // The order is the player's choice.
    let (mut t, ..) = evoked("sacrifice");
    t.resolve();
    assert!(t.in_graveyard(P0, "Emptiness") && t.in_graveyard(P0, "Flock Impostor"));
    // The Impostor returns Emptiness before it would be sacrificed.
    let (mut t, _, emptiness) = evoked("return target creature card");
    let permanent = t.g.current(emptiness);
    t.answer_targets(P0, &[o(permanent)]);
    t.resolve();
    t.resolve_all();
    assert!(t.in_hand(P0, "Emptiness") && !t.in_graveyard(P0, "Emptiness"));
    assert_eq!(t.named_on_battlefield("Flock Impostor").len(), 1);
    // Given away in response: its new controller sacrifices it.
    let (mut t, stiltzkin, emptiness) = evoked("sacrifice");
    let permanent = t.g.current(emptiness);
    add_mana(&mut t, P0, "CC");
    let targets = [P1.into(), o(permanent)];
    t.answer_targets(P0, &targets[..1]);
    activate_containing_at(&mut t, P0, stiltzkin, "gains control", &targets[1..]).unwrap();
    t.resolve();
    assert_eq!(t.obj(permanent).controller, P1);
    t.resolve_all();
    assert!(!t.on_battlefield(permanent));
    assert!(t.in_graveyard(P0, "Emptiness"));
}

#[test]
fn a_changeling_as_a_dragon_a_treasure_and_a_demon() {
    cr!("702.73a", "604.3", "205.1a", "205.3d", "205.3m", "707.9d", "708.2a");
    ruling!(
        "Ardyn, the Usurper",
        "The token is a Demon creature instead of its other types and is black instead of its other colors."
    );
    question!("name-the-rule", "ecl-5");
    const WAYFINDER: &str = "Changeling Wayfinder";
    // A Dragon card to reveal.
    let mut t = game(&[WAYFINDER, "Osseous Exhale"]);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let card = t.hand(P0, WAYFINDER);
    attack_with(&mut t, &[(bears, P1.into())]);
    let exhale = t.hand(P0, "Osseous Exhale");
    add_mana(&mut t, P0, "WC");
    t.answer_choose(P0, &[o(card)]);
    t.cast(P0, exhale).kicked(true).target(bears).go();
    t.resolve_all();
    assert_eq!(t.life(P0), 22);
    // Treasure is an artifact type: it can't be sacrificed as one.
    let mut t = game(&[WAYFINDER, "Jolene, Plundering Pugilist"]);
    t.battlefield(P0, WAYFINDER);
    let jolene = t.battlefield(P0, "Jolene, Plundering Pugilist");
    add_mana(&mut t, P0, "RC");
    assert!(activate_containing_at(&mut t, P0, jolene, "Treasure:", &[P1.into()]).is_err());
    // A copy that's a Demon has no other creature types.
    let mut t = game(&[WAYFINDER, "Ardyn, the Usurper"]);
    t.battlefield(P0, "Ardyn, the Usurper");
    let card = t.graveyard(P0, WAYFINDER);
    t.advance_to(P0, Step::BeginningOfCombat);
    t.answer_targets(P0, &[o(card)]);
    t.resolve_all();
    let token = tokens(&t, P0)[0];
    assert_eq!(types(&mut t, token), "Creature — Demon");
    let subtype = |t: &TestGame, id, s| t.obj_now(id).chars.has_subtype(s);
    assert!(!subtype(&t, token, "Shapeshifter") && !subtype(&t, token, "Dragon"));
    // A manifested creature has no creature type to share.
    let mut t = game(&[WAYFINDER, "Secret Tunnel"]);
    let changeling = t.battlefield(P0, WAYFINDER);
    let tunnel = t.battlefield(P0, "Secret Tunnel");
    let hidden = manifest_top(&mut t, P0);
    add_mana(&mut t, P0, "CCCC");
    let pair = [o(changeling), o(hidden)];
    t.answer_targets(P0, &pair);
    assert!(activate_containing(&mut t, P0, tunnel, "Two target").is_err());
    t.clear_answers();
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.answer_targets(P0, &[o(changeling), o(bears)]);
    assert!(activate_containing(&mut t, P0, tunnel, "Two target").is_ok());
    // Neither a creature nor of any creature type.
    let mut t = game(&[WAYFINDER, "Sugar Coat"]);
    let changeling = t.battlefield(P0, WAYFINDER);
    assert!(subtype(&t, changeling, "Dragon"));
    attach_new(&mut t, P1, "Sugar Coat", changeling);
    assert_eq!(types(&mut t, changeling), "Artifact — Food");
    assert!(!subtype(&t, changeling, "Shapeshifter") && !subtype(&t, changeling, "Dragon"));
}
