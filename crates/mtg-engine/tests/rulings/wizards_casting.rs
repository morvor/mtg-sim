//! Casting spells, their costs and names: what Wizards' rules team answered on Bluesky
//! (`docs/wizards-answers/index.tsv`).

use crate::r_p108_common::obj;
use crate::r_s01_common::{asked_since, stack_library, supported, tapped_lands};
use crate::r_s02_common::can_cast;
use crate::r_s06_common::activate_containing;
use crate::r_s25_common::cast_new;
use crate::wizards_common::*;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::CastMethod;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

const DISGUISE: CastMethod = CastMethod::FaceDown(KeywordKind::Disguise);

/// P0 draws `card` with Aminatou, Veil Piercer ("Each enchantment card in your hand has miracle.
/// Its miracle cost is equal to its mana cost reduced by {4}.") and casts it for its miracle cost
/// with `lands` lands of the given kind. Returns how many of them were tapped.
fn miracle(t: &mut TestGame, card: &str, land: &str, lands: usize) -> usize {
    supported("Aminatou, Veil Piercer");
    supported(card);
    t.battlefield(P0, "Aminatou, Veil Piercer");
    t.library_top(P0, card);
    t.lands(P0, land, lands);
    t.answer_yes(P0, true);
    t.answer_yes(P0, true);
    t.g.draw_cards(P0, 1);
    t.settle();
    t.resolve_all();
    tapped_lands(t, P0)
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lap5zmwppe2z (Matt Tabak, Nov 11, 2024): the
/// miracle cost Aminatou gives The Meathook Massacre, {X}{B}{B} reduced by {4}, is {B}{B} for X = 4.
#[test]
fn aminatou_reduces_the_miracle_cost_once_x_is_chosen() {
    cr!("702.94a", "601.2b", "601.2f", "107.3a");
    for (x, cost) in [(4, 2), (6, 4)] {
        let mut t = game_of(2);
        let giants: Vec<ObjectId> = ["Hill Giant", "Serra Angel", "Craw Wurm"]
            .iter()
            .map(|n| t.battlefield(P1, n))
            .collect();
        t.answer(P0, DecisionKind::X, Answer::Number(x));
        let paid = miracle(&mut t, "The Meathook Massacre", "Swamp", 5);
        assert_eq!(paid, cost, "X = {x}");
        // A 3/3, a 4/4 and a 6/4.
        let left = giants.iter().filter(|g| t.on_battlefield(**g)).count();
        assert_eq!(left, 0, "-{x}/-{x}");
        assert_eq!(t.named_on_battlefield("The Meathook Massacre").len(), 1);
    }
    // X can't be 5 with only {B}{B}: {5}{B}{B} reduced by {4} is {1}{B}{B}.
    let mut t = game_of(2);
    let dragon = t.battlefield(P1, "Shivan Dragon");
    t.answer(P0, DecisionKind::X, Answer::Number(5));
    miracle(&mut t, "The Meathook Massacre", "Swamp", 2);
    assert!(t.on_battlefield(dragon));
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3mstpszffek2m (Matt Tabak, Aug 11, 2026): the
/// mana cost is reduced to find the miracle cost; an additional cost isn't.
#[test]
fn aminatou_doesnt_reduce_a_kicker_cost() {
    cr!("702.94a", "118.8", "118.9d", "601.2f", "702.33c");
    ruling!(
        "Aminatou, Veil Piercer",
        "You may, however, pay additional costs, such as kicker."
    );
    // Marshal's Anthem: {2}{W}{W}, multikicker {1}{W}; it returns up to X creature cards from your
    // graveyard, X the number of times it was kicked. The miracle cost is {W}{W}.
    for (lands, kicks, paid) in [(6, 2, 6), (4, 1, 4), (3, 1, 2)] {
        let mut t = game_of(2);
        let cards = [
            t.graveyard(P0, "Grizzly Bears"),
            t.graveyard(P0, "Grizzly Bears"),
        ];
        t.answer(P0, DecisionKind::OptionalCost, Answer::Number(kicks));
        t.answer_targets(P0, &[obj(cards[0]), obj(cards[1])][..kicks as usize]);
        assert_eq!(miracle(&mut t, "Marshal's Anthem", "Plains", lands), paid);
        let back = t.named_on_battlefield("Grizzly Bears").len();
        assert_eq!(back, (paid - 2) / 2, "{lands} lands");
    }
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lbpghdxp7l2n (Matt Tabak, Nov 24, 2024): you
/// may choose not to put a creature card from your hand onto the battlefield.
#[test]
fn through_the_breach_may_be_declined_with_a_creature_card_in_hand() {
    cr!("608.2d");
    supported("Through the Breach");
    for accept in [false, true] {
        let mut t = game_of(2);
        t.battlefield(P1, "Containment Priest");
        let bears = t.hand(P0, "Grizzly Bears");
        t.answer_yes(P0, accept);
        let chosen = [obj(bears)];
        t.answer_choose(P0, if accept { &chosen } else { &[] });
        cast_new(&mut t, P0, "Through the Breach", &[]);
        t.resolve_all();
        assert_eq!(t.in_hand(P0, "Grizzly Bears"), !accept);
        // The Priest exiles a creature that enters without having been cast.
        assert_eq!(t.in_exile("Grizzly Bears"), accept);
        assert!(t.named_on_battlefield("Grizzly Bears").is_empty());
    }
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lghashi5k22l (Matt Tabak, Jan 24, 2025): the
/// spells are cast while Aetherflux Conduit's ability resolves, whatever their types; the permission
/// doesn't last. They come from the whole hand.
#[test]
fn aetherflux_conduits_spells_are_cast_only_as_its_ability_resolves() {
    cr!("608.2g", "118.9", "307.1");
    supported("Aetherflux Conduit");
    let mut t = game_of(2);
    // On P1's turn, when P0 couldn't cast a sorcery or a creature spell.
    t.set_step(P1, Step::Upkeep);
    let conduit = t.battlefield(P0, "Aetherflux Conduit");
    t.g.add_counters(pl(P0), "energy", 50, None);
    let in_hand = t.hand(P0, "Craw Wurm");
    let drawn_cards = stack_library(
        &mut t,
        P0,
        &[
            "Lava Axe",
            "Hill Giant",
            "Serra Angel",
            "Island",
            "Island",
            "Island",
            "Island",
        ],
    );
    let angel = drawn_cards[2];
    t.answer_targets(P0, &[pl(P1)]);
    let chosen = [in_hand, drawn_cards[0], drawn_cards[1]].map(obj);
    t.answer_choose_moved(P0, &chosen);
    t.activate(P0, conduit, 0, &[]).unwrap();
    t.resolve();
    assert_eq!(
        t.g.player(P0).counters.get("energy").copied().unwrap_or(0),
        0
    );
    let spells = |t: &TestGame| {
        let kind = |id: &&ObjectId| t.g.obj(**id).kind == mtg_engine::object::ObjKind::Card;
        t.g.stack.iter().filter(kind).count()
    };
    // (And its first ability's triggers.)
    assert_eq!(spells(&t), 3);
    let angel = t.g.current(angel);
    assert!(t.in_hand(P0, "Serra Angel"));
    t.resolve_all();
    assert_eq!(t.life(P1), 15);
    assert_eq!(t.named_on_battlefield("Craw Wurm").len(), 1);
    assert_eq!(t.named_on_battlefield("Hill Giant").len(), 1);
    // The Angel can't be cast later.
    for (p, step) in [(P1, Step::Upkeep), (P0, Step::PrecombatMain)] {
        t.set_step(p, step);
        assert!(!can_cast(&mut t, P0, angel, CastMethod::Free));
        assert!(!can_cast(&mut t, P0, angel, CastMethod::Normal));
    }
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lhcajlwl4c2j (Matt Tabak, Feb 3, 2025): cast
/// face down, a land card is a creature spell with no mana cost, which Lurrus lets you cast from
/// your graveyard.
#[test]
fn lurrus_lets_you_cast_a_land_with_disguise_face_down_from_the_graveyard() {
    cr!("702.168b", "708.4", "601.3e");
    supported("Lurrus of the Dream-Den");
    supported("Branch of Vitu-Ghazi");
    let mut t = game_of(2);
    let branch = t.graveyard(P0, "Branch of Vitu-Ghazi");
    let second = t.graveyard(P0, "Branch of Vitu-Ghazi");
    t.lands(P0, "Wastes", 6);
    assert!(!can_cast(&mut t, P0, branch, DISGUISE));
    t.battlefield(P0, "Lurrus of the Dream-Den");
    assert!(can_cast(&mut t, P0, branch, DISGUISE));
    t.cast(P0, branch).method(DISGUISE).go();
    t.resolve_all();
    let here = t.g.current(branch);
    assert!(t.on_battlefield(here) && t.obj(here).face_down);
    assert_eq!(t.pt(here), (2, 2));
    assert_eq!(tapped_lands(&t, P0), 3);
    // Once each turn.
    assert!(!can_cast(&mut t, P0, second, DISGUISE));
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3li3dxtuxz226 (Matt Tabak, Feb 13, 2025): the
/// effect that gave the spell affinity goes on applying to the permanent, which so has an ability.
#[test]
fn a_creature_cast_with_saheelis_affinity_keeps_it() {
    cr!("400.7a", "702.41a");
    supported("Saheeli, the Gifted");
    let mut t = game_of(2);
    t.battlefield(P0, "Muraganda Petroglyphs");
    let saheeli = t.battlefield(P0, "Saheeli, the Gifted");
    activate_containing(&mut t, P0, saheeli, "affinity for artifacts").unwrap();
    t.resolve_all();
    let first = cast_new(&mut t, P0, "Grizzly Bears", &[]);
    t.resolve_all();
    // Only the next spell.
    let second = cast_new(&mut t, P0, "Grizzly Bears", &[]);
    t.resolve_all();
    let has = |id: ObjectId| t.obj_now(id).has_keyword(KeywordKind::Affinity);
    assert_eq!((has(first), has(second)), (true, false));
    assert_eq!((t.pt(first), t.pt(second)), ((2, 2), (4, 4)));
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lixah33nek2f (Matt Tabak, Feb 24, 2025): in a
/// hand Brazen Borrower has only its normal name, not that of its Adventure.
#[test]
fn a_brazen_borrower_in_hand_isnt_named_petty_theft() {
    cr!("716.4");
    supported("Liar's Pendulum");
    supported("Brazen Borrower");
    // "Choose a card name. Target opponent guesses whether a card with that name is in your hand.
    // You may reveal your hand. If you do and your opponent guessed wrong, draw a card."
    for (name, is_there) in [("Petty Theft", false), ("Brazen Borrower", true)] {
        for guess in [false, true] {
            let mut t = game_of(2);
            let pendulum = t.battlefield(P0, "Liar's Pendulum");
            t.lands(P0, "Plains", 2);
            t.hand(P0, "Brazen Borrower");
            t.answer(P0, DecisionKind::Name, Answer::Text(name.into()));
            let yes_or_no = Answer::Index(usize::from(!guess));
            t.answer(P1, DecisionKind::Option, yes_or_no);
            t.answer_yes(P0, true);
            let from = t.asked().len();
            t.activate(P0, pendulum, 0, &[pl(P1)]).unwrap();
            t.resolve_all();
            assert!(asked_since(&t, from)
                .iter()
                .any(|(_, d)| matches!(d, Decision::NameCard { .. })));
            let what = format!("{name}, guess {guess}");
            assert_eq!(drawn(&t, P0), usize::from(guess != is_there), "{what}");
        }
    }
}
