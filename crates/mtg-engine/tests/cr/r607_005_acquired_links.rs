//! CR 607.5: abilities an object acquires from a continuously reevaluated effect (a
//! static ability's "have", "has all activated abilities of") are linked only to the
//! abilities acquired with them: "They can't be linked to any other ability, regardless of
//! what other abilities the object may currently have or may have had in the past."
//!
//! Their links used to be hashes of the ability's link and the granting objects' ids into
//! 0x8000–0xbfff, so two grants from objects whose ids differ by 0x4000 got the same link.
//! They're now allocated per object acquiring them (`acquired_links`), so these tests put
//! the second source 0x4000 ids after the first.

use crate::r200_common::enter_naming;
use crate::r300_common::can_cast;
use mtg_engine::acquired_links::ACQUIRED_LINK_BASE;
use mtg_engine::events::MoveCause;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::*;

/// Makes the next object's id `id` by adding objects that are in no zone.
fn next_id_is(t: &mut TestGame, id: u32) {
    let mut filler = t.g.objects[0].clone();
    filler.zone = Zone::Nowhere;
    filler.next = None;
    while (t.g.objects.len() as u32) < id {
        filler.id = ObjectId(t.g.objects.len() as u32);
        t.g.objects.push(filler.clone());
    }
}

/// The links of `id`'s abilities whose text contains `text`, in order.
fn links(t: &mut TestGame, id: ObjectId, text: &str) -> Vec<u16> {
    t.g.recompute();
    t.obj(id)
        .chars
        .abilities
        .iter()
        .filter(|a| a.text.contains(text))
        .map(|a| a.link)
        .collect()
}

fn acquired(l: u16) -> bool {
    (ACQUIRED_LINK_BASE..0xc000).contains(&l)
}

#[test]
fn abilities_two_objects_give_one_object_have_distinct_links() {
    cr!("607.5", "613.1f");
    let mut t = TestGame::new(2);
    // "Creatures you control have "{T}: Add one mana of any color.""
    let first = t.battlefield(P0, "Cryptolith Rite");
    next_id_is(&mut t, first.0 + 0x4000);
    let second = t.battlefield(P0, "Cryptolith Rite");
    assert_eq!(second.0, first.0 + 0x4000);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let l = links(&mut t, bears, "Add one mana of any color");
    assert_eq!(l.len(), 2, "{l:?}");
    assert!(l.iter().all(|x| acquired(*x)), "{l:?}");
    assert_ne!(
        l[0], l[1],
        "one grant from each Rite, not linked to each other"
    );
    // The same each time characteristics are computed.
    assert_eq!(links(&mut t, bears, "Add one mana of any color"), l);
    // A new object starts over (CR 400.7) and keeps the abilities apart too.
    let back =
        t.g.move_object(bears, Zone::Hand(P0), MoveCause::Effect, None);
    let back = back.expect("returned to hand");
    let again =
        t.g.move_object(back, Zone::Battlefield, MoveCause::Effect, Some(P0))
            .expect("back on the battlefield");
    let l2 = links(&mut t, again, "Add one mana of any color");
    assert_eq!(l2.len(), 2);
    assert_ne!(l2[0], l2[1]);
}

#[test]
fn abilities_gained_from_two_objects_keep_their_links_apart() {
    cr!("607.5", "613.1f");
    let mut t = TestGame::new(2);
    // "As long as this creature is on the battlefield, it has all activated abilities of
    // all creature cards in all graveyards."
    let ooze = t.battlefield(P0, "Necrotic Ooze");
    // "{B}{G}: Exile target creature blocking or blocked by Sisters of Stone Death." /
    // "{2}{B}: Put a creature card exiled with Sisters of Stone Death onto the battlefield
    // under your control." (linked, CR 607.2a)
    let first = t.graveyard(P0, "Sisters of Stone Death");
    next_id_is(&mut t, first.0 + 0x4000);
    let second = t.graveyard(P1, "Sisters of Stone Death");
    assert_eq!(second.0, first.0 + 0x4000);
    let exile = links(&mut t, ooze, "Exile target creature blocking");
    let put = links(&mut t, ooze, "Put a creature card exiled with");
    assert_eq!((exile.len(), put.len()), (2, 2), "{exile:?} {put:?}");
    assert!(exile.iter().chain(&put).all(|x| acquired(*x)));
    // Each Sisters' pair stays linked on the Ooze, and only to each other.
    assert_eq!(exile[0], put[0]);
    assert_eq!(exile[1], put[1]);
    assert_ne!(exile[0], exile[1]);
}

/// P0 has mana for red spells, and these two cards in hand. Returns the cards.
fn shock_and_bolt(t: &mut TestGame) -> (ObjectId, ObjectId) {
    t.lands(P0, "Mountain", 2);
    (t.hand(P0, "Shock"), t.hand(P0, "Lightning Bolt"))
}

/// Volrath's Shapeshifter ("As long as the top card of your graveyard is a creature card, this
/// creature has the full text of that card ...") has Meddling Mage's "As this creature enters,
/// choose a nonland card name." and "Spells with the chosen name can't be cast." as it enters.
/// The abilities it has from another Meddling Mage later are others: no name was chosen for them.
/// So Matt Tabak answered for Wizards on Nov 19, 2024
/// (https://bsky.app/profile/wotcmatt.bsky.social/post/3lbcom5m5wv2m).
#[test]
fn a_name_chosen_for_one_cards_text_isnt_chosen_for_anothers() {
    cr!("607.5a", "607.5", "607.2d", "612.6");
    interp!("once-each-turn-the-same-static-ability-grants-again");
    let mut t = TestGame::new(2);
    let (shock, bolt) = shock_and_bolt(&mut t);
    t.graveyard(P0, "Meddling Mage");
    let shapeshifter = enter_naming(&mut t, P0, "Volrath's Shapeshifter", "Shock");
    let is_mage = |t: &mut TestGame| {
        t.g.recompute();
        t.obj_now(shapeshifter).chars.name == "Meddling Mage"
    };
    assert!(is_mage(&mut t));
    assert!(
        !can_cast(&mut t, P0, shock),
        "the name chosen as it entered"
    );
    assert!(can_cast(&mut t, P0, bolt));
    // Another Meddling Mage on top of the graveyard.
    let second = t.graveyard(P0, "Meddling Mage");
    assert!(is_mage(&mut t));
    assert!(can_cast(&mut t, P0, shock), "no name was chosen for these");
    assert!(can_cast(&mut t, P0, bolt));
    // The first one on top again: its abilities, for which a name was chosen (the register's
    // reading; Tabak's later post of Jan 3, 2026, 3mbjxyvm65s2f, tells the two cases apart).
    t.g.move_object(second, Zone::Exile, MoveCause::Effect, None);
    assert!(is_mage(&mut t));
    assert!(!can_cast(&mut t, P0, shock));
    assert!(can_cast(&mut t, P0, bolt));
}

/// Exchange of Words: "When this enchantment enters, choose two target creatures. For as long as
/// this enchantment remains on the battlefield, exchange the text boxes of those creatures."
fn exchange(t: &mut TestGame, a: ObjectId, b: ObjectId) -> ObjectId {
    t.answer_targets(P0, &[Entity::Object(a), Entity::Object(b)]);
    let words = t.enter(P0, "Exchange of Words");
    t.settle();
    t.resolve_all();
    assert!(t.g.is_live(words));
    words
}

/// Two Meddling Mages exchange text boxes: each has the other's abilities, for which nothing was
/// chosen on it. The names they chose apply again once they have their own.
#[test]
fn the_text_of_another_object_comes_without_the_choice_made_for_it() {
    cr!("607.5a", "607.5", "607.2d", "612.5");
    interp!("ability-with-changed-text-is-the-same-ability");
    let mut t = TestGame::new(2);
    let (shock, bolt) = shock_and_bolt(&mut t);
    let a = enter_naming(&mut t, P0, "Meddling Mage", "Shock");
    let b = enter_naming(&mut t, P0, "Meddling Mage", "Lightning Bolt");
    assert!(!can_cast(&mut t, P0, shock) && !can_cast(&mut t, P0, bolt));
    let words = exchange(&mut t, a, b);
    assert!(can_cast(&mut t, P0, shock));
    assert!(can_cast(&mut t, P0, bolt));
    t.g.destroy(words, None);
    t.settle();
    assert!(!can_cast(&mut t, P0, shock) && !can_cast(&mut t, P0, bolt));
}

/// Two Fiend Hunters ("When this creature enters, you may exile another target creature." / "When
/// this creature leaves the battlefield, return the exiled card to the battlefield under its
/// owner's control.") exchange text boxes: the second ability one has now isn't linked to the one
/// it exiled a creature with.
#[test]
fn the_text_of_another_object_isnt_linked_to_what_this_one_exiled() {
    cr!("607.5", "607.2a", "612.5");
    interp!("ability-with-changed-text-is-the-same-ability");
    let mut t = TestGame::new(2);
    let mut hunter = |victim: &str| {
        let victim = t.battlefield(P1, victim);
        t.answer_targets(P0, &[Entity::Object(victim)]);
        t.answer_yes(P0, true);
        let hunter = t.enter(P0, "Fiend Hunter");
        t.settle();
        t.resolve_all();
        assert_eq!(t.zone(victim), Zone::Exile);
        (hunter, victim)
    };
    let (first, bears) = hunter("Grizzly Bears");
    let (second, elves) = hunter("Llanowar Elves");
    let words = exchange(&mut t, first, second);
    t.g.destroy(first, None);
    t.settle();
    t.resolve_all();
    assert_eq!(t.zone(bears), Zone::Exile, "exiled by its own ability");
    assert_eq!(t.zone(elves), Zone::Exile, "exiled by another object's");
    // The second has its own abilities again.
    t.g.destroy(words, None);
    t.settle();
    t.g.destroy(second, None);
    t.settle();
    t.resolve_all();
    assert_eq!(t.zone(elves), Zone::Battlefield);
    assert_eq!(t.zone(bears), Zone::Exile);
}
