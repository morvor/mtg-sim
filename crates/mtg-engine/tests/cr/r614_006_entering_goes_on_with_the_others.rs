//! CR 614.6: a permanent whose own effect replaces its entering and puts it onto the
//! battlefield ("If this land would enter, sacrifice a Forest instead. If you do, put this
//! land onto the battlefield", Heart of Yavimaya; Mox Diamond) enters by the event it would
//! have entered by, as modified: at the same time as the others of that event, which don't
//! see it on the battlefield as they enter (614.12), and as what the effect that puts it
//! there refers to (400.7j).

use crate::r614_audit_common::{
    is_tapped, mana_for, obj, option_index, pick_replacements, plus_counters, replacement_choices,
    supported,
};
use mtg_data::{cr, interp, ruling};
use mtg_engine::ability::*;
use mtg_engine::decision::Decision;
use mtg_engine::events::MoveCause;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::Zone;
use mtg_engine::replacement::{EtbInfo, MoveEv};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::CardType;
use mtg_engine::*;

/// Puts `cards` onto the battlefield at the same time under P0's control. (P0 has the
/// effects of the first one applied first, unless they answer otherwise.)
fn enter_together(t: &mut TestGame, cards: &[ObjectId]) {
    let moves = cards
        .iter()
        .map(|c| MoveEv {
            obj: *c,
            to: Zone::Battlefield,
            pos: LibraryPosition::Top,
            cause: MoveCause::Effect,
            by: Some(P0),
            etb: EtbInfo {
                controller: Some(P0),
                ..Default::default()
            },
            source: None,
        })
        .collect();
    t.g.move_objects(moves);
}

/// The two orders of `a` and `b`.
fn orders(a: ObjectId, b: ObjectId) -> [[ObjectId; 2]; 2] {
    [[a, b], [b, a]]
}

/// The names of the permanents P0 was offered to copy.
fn offered_to_copy(t: &TestGame) -> Vec<String> {
    t.asked()
        .iter()
        .filter_map(|(p, d)| match d {
            Decision::ChooseEntities {
                prompt, candidates, ..
            } if *p == P0 && prompt.contains("copy") => Some(candidates.clone()),
            _ => None,
        })
        .flatten()
        .filter_map(|e| e.object())
        .map(|o| t.g.obj(o).chars.name.to_string())
        .collect()
}

#[test]
fn a_permanent_entering_as_a_copy_cant_copy_it() {
    cr!("614.6", "614.12");
    ruling!(
        "Vesuva",
        "If Vesuva somehow enters the battlefield at the same time as another land, Vesuva can't become a copy of that land. You may choose only a land that's already on the battlefield."
    );
    ruling!(
        "Phyrexian Metamorph",
        "Phyrexian Metamorph can't become a copy of that permanent. You may choose only a permanent that's already on the battlefield."
    );
    interp!("entries-worked-out-before-anything-moves");
    for (copier, with, there) in [
        ("Vesuva", "Heart of Yavimaya", "Wastes"),
        ("Vesuva", "Sheltered Valley", "Wastes"),
        ("Phyrexian Metamorph", "Mox Diamond", "Sol Ring"),
    ] {
        supported(copier);
        supported(with);
        for order in 0..2 {
            let mut t = TestGame::new(2);
            t.battlefield(P0, "Wastes");
            t.battlefield(P0, "Sol Ring");
            let forest = t.battlefield(P0, "Forest");
            t.hand(P0, "Island");
            let with_it = t.hand(P0, with);
            let copy = t.hand(P0, copier);
            t.answer_yes(P0, true);
            enter_together(&mut t, &orders(with_it, copy)[order]);
            assert_eq!(t.named_on_battlefield(with).len(), 1, "{}", t.dump_log());
            let mut offered = offered_to_copy(&t);
            // (The Forest is offered also if it's chosen to be sacrificed first.)
            assert_eq!(offered.iter().any(|n| n == "Forest"), copier == "Vesuva");
            assert_eq!(t.g.is_live(forest), with != "Heart of Yavimaya");
            offered.retain(|n| n != "Forest");
            assert_eq!(offered, [there], "{copier} with {with}");
        }
    }
}

#[test]
fn a_permanent_counting_others_as_it_enters_doesnt_count_it() {
    cr!("614.6", "614.12");
    ruling!(
        "Crowd-Control Warden",
        "If Crowd-Control Warden enters the battlefield at the same time as one or more creatures, those creatures won't count for the purposes of Crowd-Control Warden's first ability."
    );
    ruling!(
        "Blackcleave Cliffs",
        "it doesn't take those lands into consideration when determining how many other lands you control."
    );
    ruling!(
        "Deserted Beach",
        "If this land enters the battlefield at the same time as any number of other lands, those other lands are not counted when determining if this land enters the battlefield tapped or untapped."
    );
    // March of the Machines makes Mox Diamond a creature.
    supported("Crowd-Control Warden");
    for order in 0..2 {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "March of the Machines");
        t.battlefield(P0, "Grizzly Bears");
        t.hand(P0, "Island");
        let mox = t.hand(P0, "Mox Diamond");
        let warden = t.hand(P0, "Crowd-Control Warden");
        t.answer_yes(P0, true);
        enter_together(&mut t, &orders(mox, warden)[order]);
        assert_eq!(t.named_on_battlefield("Mox Diamond").len(), 1);
        let warden = t.g.current(warden);
        assert_eq!(plus_counters(&t, warden), 1, "{}", t.dump_log());
    }
    // "Unless you control two or fewer [two or more] other lands": the land entering with it
    // doesn't count, the Forest chosen to be sacrificed for Heart of Yavimaya does.
    interp!("entries-worked-out-before-anything-moves");
    for (with, land, wastes, tapped) in [
        ("Sheltered Valley", "Blackcleave Cliffs", 2, false),
        ("Heart of Yavimaya", "Blackcleave Cliffs", 1, false),
        ("Heart of Yavimaya", "Blackcleave Cliffs", 2, true),
        ("Sheltered Valley", "Deserted Beach", 1, true),
        ("Heart of Yavimaya", "Deserted Beach", 0, true),
        ("Heart of Yavimaya", "Deserted Beach", 1, false),
    ] {
        supported(land);
        let mut t = TestGame::new(2);
        t.lands(P0, "Wastes", wastes);
        if with == "Heart of Yavimaya" {
            t.battlefield(P0, "Forest");
        }
        let with_it = t.hand(P0, with);
        let new = t.hand(P0, land);
        enter_together(&mut t, &[with_it, new]);
        assert_eq!(t.named_on_battlefield(with).len(), 1);
        let new = t.g.current(new);
        assert_eq!(is_tapped(&t, new), tapped, "{land} with {with}");
    }
}

#[test]
fn it_enters_in_one_event_with_the_others() {
    // Ingenious Artillerist: "Whenever one or more artifacts you control enter, this
    // creature deals that much damage to each opponent."
    cr!("614.6", "603.2c");
    interp!("replacing-instructions-run-as-the-effect-applies");
    supported("Ingenious Artillerist");
    for order in 0..2 {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Ingenious Artillerist");
        t.hand(P0, "Island");
        let mox = t.hand(P0, "Mox Diamond");
        let ring = t.hand(P0, "Sol Ring");
        t.answer_yes(P0, true);
        enter_together(&mut t, &orders(mox, ring)[order]);
        t.settle();
        assert_eq!(t.stack_len(), 1, "{}", t.dump_log());
        t.resolve_all();
        assert_eq!(t.life(P1), 18);
    }
}

#[test]
fn the_effect_that_puts_it_onto_the_battlefield_finds_it() {
    cr!("614.6", "400.7j");
    // "You may put an artifact card from your hand onto the battlefield. That artifact gains
    // haste. Sacrifice it at the beginning of the next end step."
    supported("Arms Race");
    let mut t = TestGame::new(2);
    let race = t.battlefield(P0, "Arms Race");
    t.lands(P0, "Mountain", 4);
    let forest = t.hand(P0, "Forest");
    let mox = t.hand(P0, "Mox Diamond");
    // (Yes to putting it there, and to discarding the Forest.)
    t.answer_yes(P0, true).answer_yes(P0, true);
    t.answer_choose(P0, &[obj(mox)]);
    t.answer_choose(P0, &[obj(forest)]);
    t.activate(P0, race, 0, &[]).expect("activated");
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Mox Diamond").len(), 1);
    assert!(t.in_graveyard(P0, "Forest"));
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert!(t.in_graveyard(P0, "Mox Diamond"), "{}", t.dump_log());

    // "Put a land card from their graveyard onto the battlefield tapped under your control.
    // It gains "If this land would leave the battlefield, exile it instead of putting it
    // anywhere else.""
    supported("Realmbreaker, the Invasion Tree");
    supported("Lotus Vale");
    let mut t = TestGame::new(2);
    let tree = t.battlefield(P0, "Realmbreaker, the Invasion Tree");
    t.lands(P0, "Wastes", 4);
    let vale = t.graveyard(P1, "Lotus Vale");
    t.answer_targets(P0, &[Entity::Player(P1)]);
    t.answer_choose(P0, &[obj(vale)]);
    t.activate(P0, tree, 0, &[]).expect("activated");
    t.resolve_all();
    let vale = t.named_on_battlefield("Lotus Vale")[0];
    assert_eq!(t.g.obj(vale).controller, P0, "{}", t.dump_log());
    // (Two of the four Wastes were tapped for {2}, the others sacrificed.)
    assert_eq!(t.named_on_battlefield("Wastes").len(), 2);
    t.g.destroy(vale, None);
    t.settle();
    assert!(t.in_exile("Lotus Vale"), "{}", t.dump_log());
}

#[test]
fn what_the_effect_that_puts_it_onto_the_battlefield_says_it_is_applies_as_it_enters() {
    cr!("611.2e", "614.6", "400.7j");
    // "Whenever Excava attacks, return up to one target artifact, creature, or non-Aura
    // enchantment card with mana value 3 or less from your graveyard to the battlefield with
    // a finality counter on it. It's a 1/1 Spirit creature with flying in addition to its
    // other types." Kinjalli's Sunwing: "Creatures your opponents control enter tapped."
    supported("Excava, the Risen Past");
    supported("Kinjalli's Sunwing");
    let mut t = TestGame::new(2);
    let excava = t.battlefield(P0, "Excava, the Risen Past");
    t.battlefield(P1, "Kinjalli's Sunwing");
    t.hand(P0, "Island");
    let mox = t.graveyard(P0, "Mox Diamond");
    t.answer_yes(P0, true);
    t.answer_targets(P0, &[obj(mox)]);
    // (Mox Diamond's own effect first.)
    pick_replacements(&mut t, P0, &[1]);
    t.attack(&[(excava, Entity::Player(P1))], &[]);
    let orders = replacement_choices(&t);
    assert_eq!(orders.len(), 1);
    assert_eq!(option_index(&orders[0].1, "Mox Diamond"), 1);
    assert!(t.in_graveyard(P0, "Island"), "{}", t.dump_log());
    let mox = t.named_on_battlefield("Mox Diamond")[0];
    let o = t.obj_now(mox);
    assert!(
        o.is(CardType::Creature) && o.is(CardType::Artifact),
        "{}",
        t.dump_log()
    );
    assert!(o.chars.has_subtype("Spirit") && o.has_keyword(KeywordKind::Flying));
    assert_eq!(t.pt(mox), (1, 1));
    assert!(is_tapped(&t, mox), "a creature as it enters");

    // "Reveal the top card of your library. If it's an artifact, creature, or land card, you
    // may put it onto the battlefield with a manifestation counter on it. That permanent is
    // an enchantment in addition to its other types."
    supported("Arbiter of the Ideal");
    supported("Lotus Vale");
    let mut t = TestGame::new(2);
    let arbiter = t.battlefield(P0, "Arbiter of the Ideal");
    t.lands(P0, "Wastes", 2);
    t.library_top(P0, "Lotus Vale");
    t.g.tap(arbiter);
    t.g.untap(arbiter);
    t.answer_yes(P0, true);
    t.resolve_all();
    let vale = t.named_on_battlefield("Lotus Vale")[0];
    let o = t.obj_now(vale);
    assert!(
        o.is(CardType::Enchantment) && o.is(CardType::Land),
        "{}",
        t.dump_log()
    );
    assert!(t.named_on_battlefield("Wastes").is_empty());
}

#[test]
fn it_enters_as_the_replaced_instruction_has_it_enter() {
    cr!("614.6");
    ruling!(
        "Heart of Yavimaya",
        "You have to sacrifice a forest before this card is put onto the battlefield, and no matter how it is put onto the battlefield."
    );
    interp!("replaced-entry-is-the-entry-as-modified");
    // "Sacrifice any number of lands. Search your library for up to that many land cards, put
    // them onto the battlefield tapped, then shuffle." (The four Forests that paid for it are
    // tapped.)
    supported("Scapeshift");
    for (land, cost) in [
        ("Lotus Vale", &["Island", "Island"][..]),
        ("Heart of Yavimaya", &["Forest"][..]),
    ] {
        supported(land);
        let mut t = TestGame::new(2);
        let found = [t.library_top(P0, land), t.library_top(P0, "Plains")];
        let forests = t.lands(P0, "Forest", 4);
        let spell = t.hand(P0, "Scapeshift");
        t.cast(P0, spell).go();
        for l in cost {
            t.battlefield(P0, l);
        }
        t.answer_choose(P0, &[obj(forests[0]), obj(forests[1])]);
        t.answer_choose(P0, &[obj(found[0]), obj(found[1])]);
        t.resolve_all();
        for card in found {
            assert!(t.on_battlefield(card), "{land}: {}", t.dump_log());
            assert!(is_tapped(&t, card), "{land}: {}", t.dump_log());
        }
        assert_eq!(t.g.player(P0).graveyard.len(), 3 + cost.len());
    }

    // "Return target permanent card with mana value 3 or less from your graveyard to the
    // battlefield with an indestructible counter on it.", the last mode of the three.
    supported("Season of the Burrow");
    for card in ["Lotus Vale", "Mox Diamond"] {
        let mut t = TestGame::new(2);
        let returned = t.graveyard(P0, card);
        t.hand(P0, "Wastes");
        mana_for(&mut t, P0, "Season of the Burrow");
        let spell = t.hand(P0, "Season of the Burrow");
        t.cast(P0, spell).modes(&[2]).target(returned).go();
        t.lands(P0, "Island", 2);
        t.answer_yes(P0, true);
        t.resolve_all();
        assert!(t.on_battlefield(returned), "{card}: {}", t.dump_log());
        assert_eq!(t.counters(returned, "indestructible"), 1, "{card}");
        let paid = if card == "Lotus Vale" {
            "Island"
        } else {
            "Wastes"
        };
        assert!(t.in_graveyard(P0, paid), "{card}: {}", t.dump_log());
    }
}

#[test]
fn a_permanent_counting_cards_in_graveyards_as_it_enters_doesnt_count_one_put_there_instead() {
    cr!("614.6", "614.12");
    ruling!(
        "Lotus Vale",
        "If you don't sacrifice the lands, Lotus Vale never enters — it goes directly to your graveyard."
    );
    interp!(
        "entries-worked-out-before-anything-moves",
        "simultaneous-entries-ordered-by-controller"
    );
    // "This creature enters with a number of +1/+1 counters on it equal to the number of land
    // cards in all graveyards." There's one, a Forest, as Lotus Vale would enter with it, and
    // P0 has no lands to sacrifice: it goes to the graveyard as Centaur Vinecrasher enters, so
    // the order their effects are applied in doesn't matter, and P0 isn't asked for it.
    supported("Centaur Vinecrasher");
    for with in ["Lotus Vale", "Heart of Yavimaya"] {
        supported(with);
        for order in 0..2 {
            let mut t = TestGame::new(2);
            t.graveyard(P1, "Forest");
            let vale = t.hand(P0, with);
            let vine = t.hand(P0, "Centaur Vinecrasher");
            enter_together(&mut t, &orders(vale, vine)[order]);
            assert!(replacement_choices(&t).is_empty());
            assert!(t.in_graveyard(P0, with), "{}", t.dump_log());
            let vine = t.g.current(vine);
            assert_eq!(plus_counters(&t, vine), 1, "{}", t.dump_log());
        }
    }
    // One that does enter from a graveyard at the same time is counted there (as Diregraf
    // Colossus counts Zombie cards, by its ruling of 2016-04-08), and so is Lotus Vale.
    for land in ["Forest", "Lotus Vale"] {
        let mut t = TestGame::new(2);
        let land = t.graveyard(P0, land);
        let vine = t.hand(P0, "Centaur Vinecrasher");
        enter_together(&mut t, &[land, vine]);
        let vine = t.g.current(vine);
        assert_eq!(plus_counters(&t, vine), 1, "{}", t.dump_log());
    }
}

#[test]
fn a_permanent_sees_a_card_put_into_the_graveyard_as_it_enters() {
    cr!("603.10", "614.6");
    ruling!(
        "Genesis Wave",
        "All of the permanents put onto the battlefield this way enter at the same time."
    );
    // "Reveal the top X cards of your library. You may put any number of permanent cards with
    // mana value X or less from among them onto the battlefield." The Gitrog Monster:
    // "Whenever one or more land cards are put into your graveyard from anywhere, draw a
    // card." Lotus Vale is put there as The Gitrog Monster enters.
    supported("Genesis Wave");
    supported("The Gitrog Monster");
    let mut t = TestGame::new(2);
    t.lands(P0, "Forest", 8);
    t.library_top(P0, "Wastes");
    let vale = t.library_top(P0, "Lotus Vale");
    let frog = t.library_top(P0, "The Gitrog Monster");
    let wave = t.hand(P0, "Genesis Wave");
    t.answer_choose(P0, &[obj(vale), obj(frog)]);
    t.cast(P0, wave).x(5).go();
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("The Gitrog Monster").len(), 1);
    assert!(t.in_graveyard(P0, "Lotus Vale"), "{}", t.dump_log());
}

#[test]
fn a_card_put_into_the_graveyard_instead_can_go_elsewhere_and_was_played() {
    cr!("614.6", "616.1", "616.2");
    interp!("land-play-replaced-into-another-zone");
    // P1's Leyline of the Void: "If a card would be put into an opponent's graveyard from
    // anywhere, exile it instead." It applies to the event as Lotus Vale's effect modified
    // it. That land was played all the same: City of Traitors ("When you play another land,
    // sacrifice this land."), tapped, is sacrificed.
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Leyline of the Void");
    let city = t.battlefield(P0, "City of Traitors");
    assert!(t.g.tap(city));
    let vale = t.hand(P0, "Lotus Vale");
    t.play_land(P0, vale).expect("played");
    t.resolve_all();
    assert!(t.in_exile("Lotus Vale"), "{}", t.dump_log());
    assert!(!t.on_battlefield(city), "{}", t.dump_log());
    assert!(t.in_exile("City of Traitors"), "{}", t.dump_log());
}
