//! CR 601.2a, 601.2g: a card is put on the stack as it's cast, before the mana abilities that
//! pay for it are activated. A mana ability that counts the cards of the zone it was cast from,
//! or needs one there, doesn't see it.

use crate::r601_audit_common::*;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

fn main_phase() -> TestGame {
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t
}

/// Whether P0 can cast `card` some way, and then casts it with the mana the engine finds.
fn casts(t: &mut TestGame, card: ObjectId) -> bool {
    let methods: Vec<CastMethod> = options(t, P0, card).into_iter().map(|o| o.method).collect();
    let Some(m) = methods
        .into_iter()
        .find(|m| can_cast(t, P0, card, m.clone()))
    else {
        return false;
    };
    t.cast(P0, card).method(m).go();
    assert!(matches!(t.zone(card), Zone::Stack));
    true
}

/// Crypt of Agadeem ("{2}, {T}: Add {B} for each black creature card in your graveyard.") and
/// Haakon, Stromgald Scourge ({1}{B}{B}), which is cast from the graveyard: three others pay
/// for it, not two and itself.
#[test]
fn an_amount_counts_the_graveyard_without_the_card_cast_from_it() {
    cr!("601.2a", "601.2g");
    for (others, castable) in [(1, false), (2, false), (3, true)] {
        let mut t = main_phase();
        t.battlefield(P0, "Crypt of Agadeem");
        t.lands(P0, "Wastes", 2);
        for _ in 0..others {
            t.graveyard(P0, "Blood Pet");
        }
        let haakon = t.graveyard(P0, "Haakon, Stromgald Scourge");
        assert_eq!(casts(&mut t, haakon), castable, "{others} others");
    }
    // A card cast from the hand takes nothing from the graveyard.
    let mut t = main_phase();
    t.battlefield(P0, "Crypt of Agadeem");
    t.lands(P0, "Wastes", 2);
    t.graveyard(P0, "Haakon, Stromgald Scourge");
    t.graveyard(P0, "Blood Pet");
    let whisper = t.hand(P0, "Night's Whisper");
    assert!(casts(&mut t, whisper));
}

/// The same where delve pays the rest: Gurmag Angler ({6}{B}), a Zombie cast from the graveyard
/// with Gisa and Geralf. Each other black creature card there makes {B} with Crypt of Agadeem
/// and is then exiled for {1}: four pay for it, not three and itself. With two and a third
/// Wastes, a Blood Pet sacrificed for {B} pays the rest with its card too. Skirk Prospector,
/// sacrificed for {R}, does with three, and not with two. Beside Deathbloom Ritualist, which makes
/// one mana for a Grizzly Bears there, a Lotus Petal and its card pay the rest with three Wastes,
/// and not with two.
#[test]
fn an_amount_beside_delve_counts_no_card_being_cast() {
    cr!("601.2a", "601.2g", "702.66a");
    let crypt = "Crypt of Agadeem";
    for (source, others, wastes, fed, castable) in [
        (crypt, 3, 2, None, false),
        (crypt, 4, 2, None, true),
        (crypt, 2, 3, Some("Blood Pet"), true),
        (crypt, 2, 2, Some("Skirk Prospector"), false),
        (crypt, 3, 2, Some("Skirk Prospector"), true),
        ("Deathbloom Ritualist", 1, 2, Some("Lotus Petal"), false),
        ("Deathbloom Ritualist", 1, 3, Some("Lotus Petal"), true),
    ] {
        let mut t = main_phase();
        t.battlefield(P0, "Gisa and Geralf");
        t.battlefield(P0, source);
        t.lands(P0, "Wastes", wastes);
        if let Some(c) = fed {
            t.battlefield(P0, c);
        }
        let other = if source == crypt {
            "Blood Pet"
        } else {
            "Grizzly Bears"
        };
        for _ in 0..others {
            t.graveyard(P0, other);
        }
        let angler = t.graveyard(P0, "Gurmag Angler");
        let what = format!("{source}, {others} others, {wastes} Wastes, {fed:?}");
        assert_eq!(casts(&mut t, angler), castable, "{what}");
    }
}

/// Deathbloom Ritualist ("Add X mana of any one color, where X is the number of creature cards
/// in your graveyard.") and Gravecrawler ({B}, cast from the graveyard with a Zombie).
#[test]
fn x_counts_the_graveyard_without_the_card_cast_from_it() {
    cr!("601.2a", "601.2g");
    for (other, castable) in [(None, false), (Some("Grizzly Bears"), true)] {
        let mut t = main_phase();
        t.battlefield(P0, "Deathbloom Ritualist");
        t.battlefield(P0, "Walking Corpse");
        if let Some(o) = other {
            t.graveyard(P0, o);
        }
        let crawler = t.graveyard(P0, "Gravecrawler");
        assert_eq!(casts(&mut t, crawler), castable, "{other:?}");
    }
}

/// Corrupted Grafstone ("Choose a color of a card in your graveyard. Add one mana of that
/// color.").
#[test]
fn the_colors_of_a_graveyard_are_those_of_the_cards_left_in_it() {
    cr!("601.2a", "601.2g");
    for (other, castable) in [
        (None, false),
        (Some("Grizzly Bears"), false),
        (Some("Blood Pet"), true),
    ] {
        let mut t = main_phase();
        t.battlefield(P0, "Corrupted Grafstone");
        t.battlefield(P0, "Walking Corpse");
        if let Some(o) = other {
            t.graveyard(P0, o);
        }
        let crawler = t.graveyard(P0, "Gravecrawler");
        assert_eq!(casts(&mut t, crawler), castable, "{other:?}");
    }
}

/// Pit of Offerings ("When this land enters, exile up to three target cards from graveyards."
/// and "{T}: Add one mana of any of the exiled cards' colors.") and Squee, the Immortal
/// ({1}{R}{R}), which can be cast from exile: its own red isn't there for it.
#[test]
fn the_colors_of_exiled_cards_are_those_of_the_cards_left_in_exile() {
    cr!("601.2a", "601.2g");
    for (other, castable) in [("Grizzly Bears", false), ("Goblin Piker", true)] {
        let mut t = main_phase();
        t.lands(P0, "Mountain", 1);
        t.lands(P0, "Wastes", 1);
        let squee = t.graveyard(P0, "Squee, the Immortal");
        let other_card = t.graveyard(P0, other);
        t.answer_targets(P0, &[Entity::Object(squee), Entity::Object(other_card)]);
        let pit = t.enter(P0, "Pit of Offerings");
        t.resolve_all();
        t.g.obj_mut(pit).tapped = false;
        let squee = t.g.current(squee);
        assert_eq!(t.zone(squee), Zone::Exile);
        assert_eq!(casts(&mut t, squee), castable, "{other}");
    }
}

/// Chrome Mox ("{T}: Add one mana of any of the exiled card's colors.") with Squee, the Immortal
/// exiled with it: its red pays for Ash Zealot ({R}{R}), but not for Squee ({1}{R}{R}), which
/// isn't in exile any more.
#[test]
fn the_color_of_the_card_exiled_with_a_permanent_isnt_there_for_that_card() {
    cr!("601.2a", "601.2g");
    for (mountains, castable) in [(1, false), (2, true)] {
        let mut t = main_phase();
        t.lands(P0, "Mountain", mountains);
        t.lands(P0, "Wastes", 1);
        let squee = t.hand(P0, "Squee, the Immortal");
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[Entity::Object(squee)]);
        t.enter(P0, "Chrome Mox");
        t.resolve_all();
        let squee = t.g.current(squee);
        assert_eq!(t.zone(squee), Zone::Exile);
        let zealot = t.hand(P0, "Ash Zealot");
        assert!(can_cast(&mut t, P0, zealot, CastMethod::Normal));
        assert_eq!(casts(&mut t, squee), castable, "{mountains} Mountains");
    }
}

/// Lys Alana Dignitary ("{T}: Add {G}{G}. Activate only if there is an Elf card in your
/// graveyard.") and Llanowar Elves cast with Underworld Breach: the mana is made before the
/// other cards are exiled, but after the Elves have left the graveyard.
#[test]
fn a_condition_needs_another_card_than_the_one_cast() {
    cr!("601.2a", "601.2g");
    for (third, castable) in [("Grizzly Bears", false), ("Elvish Mystic", true)] {
        let mut t = main_phase();
        t.battlefield(P0, "Lys Alana Dignitary");
        t.battlefield(P0, "Underworld Breach");
        t.graveyard(P0, "Grizzly Bears");
        t.graveyard(P0, "Grizzly Bears");
        t.graveyard(P0, third);
        let elves = t.graveyard(P0, "Llanowar Elves");
        assert_eq!(casts(&mut t, elves), castable, "{third}");
    }
}

/// Skirge Familiar ("Discard a card: Add {B}.") and Cadaverous Bloom ("Exile a card from your
/// hand: Add {B}{B} or {G}{G}."): the card being cast isn't in the hand.
#[test]
fn the_card_being_cast_isnt_discarded_or_exiled_for_its_own_mana() {
    cr!("601.2a", "601.2g", "601.2h");
    ruling!(
        "Skirge Familiar",
        "Skirge Familiar's activated ability is a mana ability."
    );
    for source in ["Skirge Familiar", "Cadaverous Bloom"] {
        for others in 0..2 {
            let mut t = main_phase();
            t.battlefield(P0, source);
            for _ in 0..others {
                t.hand(P0, "Grizzly Bears");
            }
            let bears = t.battlefield(P1, "Grizzly Bears");
            let disfigure = t.hand(P0, "Disfigure");
            let can = can_cast(&mut t, P0, disfigure, CastMethod::Normal);
            assert_eq!(can, others == 1, "{source}");
            if can {
                t.cast(P0, disfigure).target(bears).go();
                assert_eq!(t.hand_size(P0), 0, "{source}");
            }
        }
    }
}

/// Mul Daya Channelers ("As long as the top card of your library is a land card, this creature
/// has '{T}: Add two mana of any one color.'") and Future Sight: a land under the Grizzly Bears
/// cast from the top isn't revealed until the spell becomes cast. It counts where the Bears are
/// cast from the hand.
#[test]
fn a_land_under_the_card_cast_from_the_library_isnt_revealed_for_its_mana() {
    cr!("401.5", "601.2a", "601.2g");
    ruling!(
        "Mul Daya Channelers",
        "the new top card won't be revealed until you finish doing so"
    );
    interp!("top-card-conditions-read-an-unrevealed-card");
    for from_library in [true, false] {
        let mut t = main_phase();
        t.battlefield(P0, "Future Sight");
        t.battlefield(P0, "Mul Daya Channelers");
        t.library_top(P0, "Forest");
        let bears = if from_library {
            t.library_top(P0, "Grizzly Bears")
        } else {
            t.hand(P0, "Grizzly Bears")
        };
        t.recompute();
        assert_eq!(casts(&mut t, bears), !from_library);
    }
}
