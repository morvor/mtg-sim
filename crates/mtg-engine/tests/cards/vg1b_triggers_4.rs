//! Structure-coverage tests (item `verified-gap-1`, half B), triggered abilities, part 4:
//! dies and enters triggers whose structures alone kept two or more round-trip cards from
//! being verified. One card is tested per structure (its other cards share it).

use super::vg1b_common::*;
use mtg_engine::decision::Answer;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::types::{CardType, Color, ColorSet};
use mtg_engine::*;

// ---------------------------------------------------------------------------
// "When ~ dies, ..."
// ---------------------------------------------------------------------------

#[test]
fn dies_you_may_fetch_a_basic_land_tapped() {
    cr!("603.6c", "603.5", "701.23a");
    // Viridian Emissary: "When ~ dies, you may search your library for a basic land card,
    // put it onto the battlefield tapped, then shuffle."
    supported("Viridian Emissary");
    let mut t = TestGame::new(2);
    let c = t.battlefield(P0, "Viridian Emissary");
    t.library_top(P0, "Forest");
    t.answer_yes(P0, true);
    kill(&mut t, c);
    let f = t.named_on_battlefield("Forest");
    assert_eq!(f.len(), 1);
    assert!(t.obj_now(f[0]).tapped);
    assert!(shuffled(&t, P0));
}

#[test]
fn dies_you_may_put_a_minus_counter_on_target_creature() {
    cr!("603.6c", "603.5", "122.1", "704.5f");
    // Festering Mummy: "When ~ dies, you may put a -1/-1 counter on target creature."
    supported("Festering Mummy");
    let mut t = TestGame::new(2);
    let c = t.battlefield(P0, "Festering Mummy");
    let elves = t.battlefield(P1, "Llanowar Elves");
    t.answer_targets(P0, &[obj(elves)]);
    t.answer_yes(P0, true);
    kill(&mut t, c);
    assert!(!t.on_battlefield(elves), "a 1/1 with a -1/-1 counter");
}

#[test]
fn dies_each_player_mills_three() {
    cr!("603.6c", "701.17a");
    // Koma's Faithful: "When ~ dies, each player mills three cards."
    supported("Koma's Faithful");
    let mut t = TestGame::new(2);
    let c = t.battlefield(P0, "Koma's Faithful");
    kill(&mut t, c);
    assert_eq!(t.graveyard_size(P0), 4, "three cards and the Faithful");
    assert_eq!(t.graveyard_size(P1), 3);
}

#[test]
fn dies_create_a_token_with_a_restriction_or_keyword() {
    cr!("603.6c", "111.1", "509.1b");
    // Harried Spearguard: "When ~ dies, create a 1/1 black Rat creature token with "~
    // can't block.""
    supported("Harried Spearguard");
    let mut t = TestGame::new(2);
    let c = t.battlefield(P0, "Harried Spearguard");
    kill(&mut t, c);
    let r = tokens(&t, P0, "Rat");
    assert_eq!(r.len(), 1);
    assert_eq!(t.pt(r[0]), (1, 1));
    assert_eq!(t.obj_now(r[0]).chars.colors, ColorSet::single(Color::Black));
    // It can't block.
    let attacker = t.battlefield(P1, "Grizzly Bears");
    t.set_step(P1, mtg_engine::turn::Step::PrecombatMain);
    t.attack(&[(attacker, Entity::Player(P0))], &[(r[0], attacker)]);
    assert_eq!(t.life(P0), 18, "the Rat couldn't block");

    // Thopter Mechanic: "When ~ dies, create a 1/1 colorless Thopter artifact creature
    // token with flying." / Hunted Witness: "... 1/1 white Soldier creature token with
    // lifelink."
    for (name, sub, kw, artifact, colors) in [
        (
            "Thopter Mechanic",
            "Thopter",
            KeywordKind::Flying,
            true,
            ColorSet::default(),
        ),
        (
            "Hunted Witness",
            "Soldier",
            KeywordKind::Lifelink,
            false,
            ColorSet::single(Color::White),
        ),
    ] {
        supported(name);
        let mut t = TestGame::new(2);
        let c = t.battlefield(P0, name);
        kill(&mut t, c);
        let tk = tokens(&t, P0, sub);
        assert_eq!(tk.len(), 1, "{name}");
        assert_eq!(t.pt(tk[0]), (1, 1), "{name}");
        assert!(t.obj_now(tk[0]).has_keyword(kw), "{name}");
        assert_eq!(t.obj_now(tk[0]).is(CardType::Artifact), artifact, "{name}");
        assert_eq!(t.obj_now(tk[0]).chars.colors, colors, "{name}");
    }
}

#[test]
fn dies_create_a_token_with_an_activated_ability() {
    cr!("603.6c", "111.1", "602.5d");
    // Nezumi Linkbreaker: "When ~ dies, create a 1/1 red Mercenary creature token with
    // "{T}: Target creature you control gets +1/+0 until end of turn. Activate only as a
    // sorcery.""
    supported("Nezumi Linkbreaker");
    let mut t = TestGame::new(2);
    let c = t.battlefield(P0, "Nezumi Linkbreaker");
    let bears = t.battlefield(P0, "Grizzly Bears");
    kill(&mut t, c);
    let m = tokens(&t, P0, "Mercenary");
    assert_eq!(m.len(), 1);
    assert_eq!(t.obj_now(m[0]).chars.colors, ColorSet::single(Color::Red));
    t.g.objects[m[0].0 as usize].summoning_sick = false;
    t.activate(P0, m[0], 0, &[obj(bears)]).unwrap();
    t.resolve_all();
    assert_eq!(t.pt(bears), (3, 2));
}

#[test]
fn dies_incubate_three() {
    cr!("603.6c", "701.53a", "111.10i");
    // Injector Crocodile: "When ~ dies, incubate 3."
    supported("Injector Crocodile");
    let mut t = TestGame::new(2);
    let c = t.battlefield(P0, "Injector Crocodile");
    kill(&mut t, c);
    let i = tokens(&t, P0, "Incubator");
    assert_eq!(i.len(), 1);
    assert_eq!(t.counters(i[0], "+1/+1"), 3);
    assert!(
        !t.obj_now(i[0]).is_creature(),
        "an artifact until it transforms"
    );
}

#[test]
fn dies_target_player_mills_five() {
    cr!("603.6c", "115.1", "701.17a");
    // Mindeye Drake: "When ~ dies, target player mills five cards."
    supported("Mindeye Drake");
    let mut t = TestGame::new(2);
    let c = t.battlefield(P0, "Mindeye Drake");
    t.answer_targets(P0, &[Entity::Player(P1)]);
    kill(&mut t, c);
    assert_eq!(t.graveyard_size(P1), 5);
    assert_eq!(t.library_size(P1), 25);
}

#[test]
fn dies_return_another_elf_card() {
    cr!("603.6c", "603.10a", "115.1");
    // Elderfang Ritualist: "When ~ dies, return another target Elf card from your
    // graveyard to your hand."
    supported("Elderfang Ritualist");
    let mut t = TestGame::new(2);
    let c = t.battlefield(P0, "Elderfang Ritualist");
    let elf = t.graveyard(P0, "Llanowar Elves");
    let bears = t.graveyard(P0, "Grizzly Bears");
    t.answer_targets(P0, &[obj(elf)]);
    kill(&mut t, c);
    let ch = target_choices(&t, P0).pop().unwrap();
    assert_eq!(ch, vec![obj(elf)], "not itself, not a non-Elf");
    assert!(!ch.contains(&obj(bears)));
    assert_eq!(t.zone(elf), Zone::Hand(P0));
    assert!(t.in_graveyard(P0, "Elderfang Ritualist"));
}

#[test]
fn dies_each_player_draws() {
    cr!("603.6c", "121.1");
    // Runed Servitor: "When ~ dies, each player draws a card."
    supported("Runed Servitor");
    let mut t = TestGame::new(2);
    let c = t.battlefield(P0, "Runed Servitor");
    kill(&mut t, c);
    assert_eq!((t.hand_size(P0), t.hand_size(P1)), (1, 1));
}

#[test]
fn dies_it_deals_two_damage_to_you() {
    cr!("603.6c", "603.10a", "120.3a");
    // Sell-Sword Brute: "When ~ dies, it deals 2 damage to you."
    supported("Sell-Sword Brute");
    let mut t = TestGame::new(2);
    let c = t.battlefield(P0, "Sell-Sword Brute");
    kill(&mut t, c);
    assert_eq!((t.life(P0), t.life(P1)), (18, 20));
}

#[test]
fn dies_you_may_tutor_a_card_of_a_type() {
    cr!("603.6c", "603.5", "701.23a");
    // Wirewood Herald: "When ~ dies, you may search your library for an Elf card, reveal
    // that card, put it into your hand, then shuffle."
    supported("Wirewood Herald");
    let mut t = TestGame::new(2);
    let c = t.battlefield(P0, "Wirewood Herald");
    let elf = t.library_top(P0, "Llanowar Elves");
    t.library_top(P0, "Grizzly Bears");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[obj(elf)]);
    kill(&mut t, c);
    assert_eq!(last_offered(&t), vec![obj(elf)], "an Elf card");
    assert!(t.in_hand(P0, "Llanowar Elves"));
    assert_eq!(t.hand_size(P0), 1);
    assert!(shuffled(&t, P0));
}

// ---------------------------------------------------------------------------
// "When ~ enters, ..."
// ---------------------------------------------------------------------------

#[test]
fn aura_enters_enchanted_creature_fights() {
    cr!("603.6a", "701.14a", "303.4");
    // Pitiless Fists: "When this Aura enters, enchanted creature fights up to one target
    // creature an opponent controls." "Enchanted creature gets +2/+2."
    supported("Pitiless Fists");
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let giant = t.battlefield(P1, "Hill Giant");
    let c = pay(&mut t, P0, "Pitiless Fists");
    t.cast(P0, c).target(bears).go();
    t.answer_targets(P0, &[obj(giant)]);
    t.resolve_all();
    assert!(!t.on_battlefield(giant), "4 damage to a 3/3");
    assert_eq!(damage(&t, bears), 3);
    assert!(t.on_battlefield(bears), "a 4/4");
}

#[test]
fn enters_your_creature_gains_protection_from_a_chosen_color() {
    cr!("603.6a", "702.16b", "611.2a");
    // Midvast Protector: "When ~ enters, target creature you control gains protection from
    // the color of your choice until end of turn."
    supported("Midvast Protector");
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.answer_targets(P0, &[obj(bears)]);
    let i = Color::ALL.iter().position(|c| *c == Color::Red).unwrap();
    t.answer(P0, DecisionKind::Option, Answer::Index(i));
    etb(&mut t, P0, "Midvast Protector");
    // P1 can't target it with a red spell, and red damage to it is prevented.
    t.set_step(P1, mtg_engine::turn::Step::PrecombatMain);
    t.lands(P1, "Mountain", 1);
    let b = t.hand(P1, "Lightning Bolt");
    t.cast(P1, b).target(Entity::Player(P0)).go();
    let ch = target_choices(&t, P1).pop().unwrap();
    assert!(!ch.contains(&obj(bears)), "protection from red");
    t.resolve_all();
    assert!(t.obj_now(bears).has_keyword(KeywordKind::Protection));
}

#[test]
fn enters_return_a_card_of_a_type_from_your_graveyard() {
    cr!("603.6a", "115.1");
    // Barrow Witches: "When ~ enters, return target Knight card from your graveyard to
    // your hand." / Trusty Packbeast: "... target artifact card ..." / Pillardrop Rescuer:
    // "... target creature card with mana value 3 or less ..."
    rows(
        &[
            ("Barrow Witches", "White Knight", "Grizzly Bears"),
            ("Trusty Packbeast", "Sol Ring", "Grizzly Bears"),
            ("Pillardrop Rescuer", "Grizzly Bears", "Hill Giant"),
            ("Restoration Gearsmith", "Grizzly Bears", "Forest"),
        ],
        |r| r.0,
        |&(name, right, wrong)| {
            supported(name);
            let mut t = TestGame::new(2);
            let r = t.graveyard(P0, right);
            let w = t.graveyard(P0, wrong);
            t.answer_targets(P0, &[obj(r)]);
            etb(&mut t, P0, name);
            let ch = target_choices(&t, P0).pop().unwrap();
            assert_eq!(ch, vec![obj(r)], "not the {wrong}");
            assert_eq!(t.zone(r), Zone::Hand(P0));
            assert_eq!(t.zone(w), Zone::Graveyard(P0));
        },
    );
}

#[test]
fn enters_create_a_creature_token() {
    cr!("603.6a", "111.1");
    // Jungleborn Pioneer: "When ~ enters, create a 1/1 blue Merfolk creature token with
    // hexproof." / Tunnel Surveyor: "... a 1/1 white Glimmer enchantment creature token."
    supported("Jungleborn Pioneer");
    let mut t = TestGame::new(2);
    etb(&mut t, P0, "Jungleborn Pioneer");
    let m: Vec<_> = tokens(&t, P0, "Merfolk");
    assert_eq!(m.len(), 1);
    assert!(t.obj_now(m[0]).has_keyword(KeywordKind::Hexproof));
    assert_eq!(t.obj_now(m[0]).chars.colors, ColorSet::single(Color::Blue));
    supported("Tunnel Surveyor");
    let mut t = TestGame::new(2);
    etb(&mut t, P0, "Tunnel Surveyor");
    let g = tokens(&t, P0, "Glimmer");
    assert_eq!(g.len(), 1);
    assert!(t.obj_now(g[0]).is(CardType::Enchantment) && t.obj_now(g[0]).is_creature());
    assert_eq!(t.pt(g[0]), (1, 1));
}

#[test]
fn enters_counter_on_each_creature_you_control_with_a_counter() {
    cr!("603.6a", "122.1");
    // Patron of the Valiant: "When ~ enters, put a +1/+1 counter on each creature you
    // control with a +1/+1 counter on it."
    supported("Patron of the Valiant");
    let mut t = TestGame::new(2);
    let a = with_p1p1(&mut t, P0, "Grizzly Bears", 1);
    let b = t.battlefield(P0, "Grizzly Bears");
    let theirs = with_p1p1(&mut t, P1, "Grizzly Bears", 1);
    etb(&mut t, P0, "Patron of the Valiant");
    assert_eq!(t.counters(a, "+1/+1"), 2);
    assert_eq!(t.counters(b, "+1/+1"), 0);
    assert_eq!(t.counters(theirs, "+1/+1"), 1);
}

#[test]
fn enters_you_may_have_target_opponent_discard() {
    cr!("603.6a", "603.5", "701.9a");
    // Ebon Dragon: "When ~ enters, you may have target opponent discard a card."
    supported("Ebon Dragon");
    let mut t = TestGame::new(2);
    let card = t.hand(P1, "Grizzly Bears");
    t.answer_targets(P0, &[Entity::Player(P1)]);
    t.answer_yes(P0, true);
    etb(&mut t, P0, "Ebon Dragon");
    assert_eq!(t.zone(card), Zone::Graveyard(P1));
}

#[test]
fn enters_you_may_return_target_tapped_creature() {
    cr!("603.6a", "603.5", "115.1");
    // Spellweaver Duo: "When ~ enters, you may return target tapped creature to its
    // owner's hand."
    supported("Spellweaver Duo");
    let mut t = TestGame::new(2);
    let tapped = t.battlefield(P1, "Hill Giant");
    let untapped = t.battlefield(P1, "Grizzly Bears");
    t.g.tap(tapped);
    t.answer_targets(P0, &[obj(tapped)]);
    t.answer_yes(P0, true);
    etb(&mut t, P0, "Spellweaver Duo");
    let ch = target_choices(&t, P0).pop().unwrap();
    assert!(!ch.contains(&obj(untapped)));
    assert_eq!(t.zone(tapped), Zone::Hand(P1));
}

#[test]
fn enters_look_at_the_top_cards_and_take_one_of_a_type() {
    cr!("603.6a", "701.20a", "401.4");
    // Glint-Nest Crane: "When ~ enters, look at the top four cards of your library. You may
    // reveal an artifact card from among them and put it into your hand. Put the rest on
    // the bottom of your library in any order." / Foul Emissary: "... a creature card ..."
    rows(
        &[
            ("Glint-Nest Crane", "Sol Ring", "Grizzly Bears"),
            ("Foul Emissary", "Grizzly Bears", "Sol Ring"),
        ],
        |r| r.0,
        |&(name, right, wrong)| {
            supported(name);
            let mut t = TestGame::new(2);
            let r = t.library_top(P0, right);
            let w = t.library_top(P0, wrong);
            t.answer_choose(P0, &[obj(r)]);
            etb(&mut t, P0, name);
            assert_eq!(last_offered(&t), vec![obj(r)], "not the {wrong}");
            assert_eq!(t.zone(r), Zone::Hand(P0));
            assert_eq!(t.zone(w), Zone::Library(P0));
            assert_eq!(t.hand_size(P0), 1);
            let lib = &t.g.player(P0).library;
            let top = mtg_engine::library::top_cards(&t.g, P0, 3);
            assert!(
                !top.contains(&t.g.current(w)),
                "the rest went to the bottom"
            );
            assert_eq!(lib.len(), 31);
        },
    );
}

#[test]
fn enters_exile_target_players_graveyard_counters_per_creature_card() {
    cr!("603.6a", "115.1", "122.1");
    // Malanthrope: "When ~ enters, exile target player's graveyard. Put a +1/+1 counter on
    // ~ for each creature card exiled this way."
    supported("Malanthrope");
    let mut t = TestGame::new(2);
    t.graveyard(P1, "Grizzly Bears");
    t.graveyard(P1, "Hill Giant");
    t.graveyard(P1, "Forest");
    t.answer_targets(P0, &[Entity::Player(P1)]);
    let c = etb(&mut t, P0, "Malanthrope");
    assert_eq!(t.graveyard_size(P1), 0);
    assert_eq!(t.counters(c, "+1/+1"), 2);
}

#[test]
fn enters_another_creature_you_control_gains_deathtouch() {
    cr!("603.6a", "702.2b", "611.2a");
    // Toxic Scorpion: "When ~ enters, another target creature you control gains deathtouch
    // until end of turn."
    supported("Toxic Scorpion");
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let theirs = t.battlefield(P1, "Grizzly Bears");
    t.answer_targets(P0, &[obj(bears)]);
    let c = etb(&mut t, P0, "Toxic Scorpion");
    let ch = target_choices(&t, P0).pop().unwrap();
    assert_eq!(ch, vec![obj(bears)]);
    assert!(!ch.contains(&obj(c)) && !ch.contains(&obj(theirs)));
    assert!(t.obj_now(bears).has_keyword(KeywordKind::Deathtouch));
    next_turn(&mut t);
    assert!(!t.obj_now(bears).has_keyword(KeywordKind::Deathtouch));
}

#[test]
fn enters_target_opponent_sacrifices_a_creature() {
    cr!("603.6a", "701.21a", "115.1");
    // Trial of Ambition: "When ~ enters, target opponent sacrifices a creature of their
    // choice."
    supported("Trial of Ambition");
    let mut t = TestGame::new(2);
    let a = t.battlefield(P1, "Grizzly Bears");
    let b = t.battlefield(P1, "Hill Giant");
    t.answer_targets(P0, &[Entity::Player(P1)]);
    t.answer_choose(P1, &[obj(a)]);
    etb(&mut t, P0, "Trial of Ambition");
    assert!(!t.on_battlefield(a));
    assert!(t.on_battlefield(b));
}

#[test]
fn enters_put_up_to_one_instant_or_sorcery_on_top_of_library() {
    cr!("603.6a", "115.1");
    // Meldweb Curator: "When ~ enters, put up to one target instant or sorcery card from
    // your graveyard on top of your library."
    supported("Meldweb Curator");
    let mut t = TestGame::new(2);
    let bolt = t.graveyard(P0, "Lightning Bolt");
    let bears = t.graveyard(P0, "Grizzly Bears");
    t.answer_targets(P0, &[obj(bolt)]);
    etb(&mut t, P0, "Meldweb Curator");
    assert!(!target_choices(&t, P0).pop().unwrap().contains(&obj(bears)));
    assert_eq!(
        mtg_engine::library::top_cards(&t.g, P0, 1),
        vec![t.g.current(bolt)]
    );
}

#[test]
fn enters_sacrifice_it_unless_you_discard_a_creature_card() {
    cr!("603.6a", "701.21a", "118.12a");
    // Hidden Horror: "When ~ enters, sacrifice it unless you discard a creature card."
    supported("Hidden Horror");
    let mut t = TestGame::new(2);
    let bears = t.hand(P0, "Grizzly Bears");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[obj(bears)]);
    let c = etb(&mut t, P0, "Hidden Horror");
    assert!(t.on_battlefield(c), "discarded a creature card");
    assert_eq!(t.zone(bears), Zone::Graveyard(P0));
    let mut t = TestGame::new(2);
    t.hand(P0, "Lightning Bolt");
    let c = etb(&mut t, P0, "Hidden Horror");
    assert!(!t.on_battlefield(c), "no creature card to discard");
    assert_eq!(t.hand_size(P0), 1);
}

#[test]
fn enters_if_an_opponent_controls_more_lands_fetch_a_plains() {
    cr!("603.6a", "603.4", "701.23a");
    // Scouting Hawk: "When ~ enters, if an opponent controls more lands than you, search
    // your library for a basic Plains card, put it onto the battlefield tapped, then
    // shuffle."
    supported("Scouting Hawk");
    let mut t = TestGame::new(2);
    t.lands(P1, "Forest", 2);
    t.lands(P0, "Forest", 1);
    t.library_top(P0, "Plains");
    t.library_top(P0, "Forest");
    etb(&mut t, P0, "Scouting Hawk");
    let p = t.named_on_battlefield("Plains");
    assert_eq!(p.len(), 1);
    assert!(t.obj_now(p[0]).tapped);
    // With as many lands, it doesn't trigger.
    let mut t = TestGame::new(2);
    t.lands(P1, "Forest", 1);
    t.lands(P0, "Forest", 1);
    t.library_top(P0, "Plains");
    etb(&mut t, P0, "Scouting Hawk");
    assert!(t.named_on_battlefield("Plains").is_empty());
}
