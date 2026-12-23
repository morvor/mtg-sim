//! CR 118.11, 118.12: "If [a player] does" checks whether the player chose or started to do
//! it, "regardless of what events actually occurred", for moves, token creations and
//! counters a replacement effect changes; not when the action couldn't be started
//! (register `if-you-do-holds-though-the-action-was-replaced`, decided by the user on Dec
//! 23). "When you do" asks what happened (CR 603.12).

use super::r105_util::{card_from_text, put_in_hand};
use crate::r603_audit_common::supported;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

/// P0 casts a {0} sorcery with this text, with these targets, and everything resolves.
fn cast_text(t: &mut TestGame, text: &str, targets: &[Entity]) {
    let def = card_from_text("If You Do Test", "{0}", "Sorcery", None, text);
    let spell = put_in_hand(t, P0, def);
    t.set_step(P0, Step::PrecombatMain);
    t.cast(P0, spell).targets(targets).go();
    t.resolve_all();
}

#[test]
fn a_creature_card_exiled_instead_of_put_onto_the_battlefield() {
    cr!("118.11", "118.12", "603.12", "614.6");
    interp!("if-you-do-holds-though-the-action-was-replaced");
    // P1's Containment Priest exiles the Grizzly Bears P0 chooses to put onto the
    // battlefield. "If you do" holds; "When you do" doesn't trigger, since nothing was put
    // onto the battlefield.
    for (clause, priest, life) in [
        ("If you do, you gain 3 life.", false, 23),
        ("If you do, you gain 3 life.", true, 23),
        ("When you do, you gain 3 life.", false, 23),
        ("When you do, you gain 3 life.", true, 20),
    ] {
        let mut t = TestGame::new(2);
        if priest {
            t.battlefield(P1, "Containment Priest");
        }
        let bears = t.hand(P0, "Grizzly Bears");
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[Entity::Object(bears)]);
        let text =
            format!("You may put a creature card from your hand onto the battlefield. {clause}");
        cast_text(&mut t, &text, &[]);
        assert_eq!(t.in_exile("Grizzly Bears"), priest, "{clause} {priest}");
        assert_eq!(t.life(P0), life, "{clause} {priest}: {}", t.dump_log());
    }
}

#[test]
fn an_untapping_a_stun_counter_replaces_was_done_but_didnt_happen() {
    cr!("118.12", "603.12", "122.1d");
    interp!("if-you-do-holds-though-the-action-was-replaced");
    // "If a permanent with a stun counter on it would become untapped, instead remove a stun
    // counter from it": chosen, so "If you do" holds, but nothing untapped ("When you do").
    // An untapped creature can't be untapped at all.
    for (clause, tapped, stunned, life) in [
        ("If you do", true, false, 23),
        ("If you do", true, true, 23),
        ("If you do", false, false, 20),
        ("When you do", true, false, 23),
        ("When you do", true, true, 20),
        ("When you do", false, false, 20),
    ] {
        let mut t = TestGame::new(2);
        let bears = t.battlefield(P1, "Grizzly Bears");
        t.g.obj_mut(bears).tapped = tapped;
        if stunned {
            t.g.add_counters(Entity::Object(bears), counters::STUN, 1, None);
        }
        t.answer_yes(P0, true);
        let text = format!("You may untap target creature. {clause}, you gain 3 life.");
        cast_text(&mut t, &text, &[Entity::Object(bears)]);
        assert_eq!(t.obj_now(bears).tapped, stunned, "{clause}");
        let what = format!("{clause}, tapped: {tapped}, stunned: {stunned}");
        assert_eq!(t.life(P0), life, "{what}: {}", t.dump_log());
    }
}

#[test]
fn a_move_that_cant_be_started_wasnt_done() {
    cr!("118.12", "614.17");
    interp!("if-you-do-holds-though-the-action-was-replaced");
    supported("Grafdigger's Cage");
    // "Return target creature card from your graveyard to the battlefield. If you do, ...":
    // done though Containment Priest exiles it, not with Grafdigger's Cage ("Creature cards
    // in graveyards and libraries can't enter the battlefield.").
    for (with, zone, life) in [
        ("Containment Priest", Zone::Exile, 23),
        ("Grafdigger's Cage", Zone::Graveyard(P0), 20),
    ] {
        let mut t = TestGame::new(2);
        t.battlefield(P1, with);
        let bears = t.graveyard(P0, "Grizzly Bears");
        cast_text(
            &mut t,
            "Return target creature card from your graveyard to the battlefield. If you do, you gain 3 life.",
            &[Entity::Object(bears)],
        );
        assert_eq!(t.zone(t.g.current(bears)), zone, "{with}");
        assert_eq!(t.life(P0), life, "{with}");
    }
}

#[test]
fn counters_reduced_to_none_were_put_but_counters_that_cant_be_werent() {
    cr!("118.12", "614.17");
    interp!("if-you-do-holds-though-the-action-was-replaced");
    // P1's Vorinclex, Monstrous Raider ("If an opponent would put one or more counters on a
    // permanent or player, they put half that many ... instead, rounded down.") leaves
    // none of P0's one counter: P0 started to put it. With Solemnity ("Counters can't be
    // put on artifacts, creatures, enchantments, or lands.") P0 couldn't.
    for (with, counters, life) in [
        ("Grizzly Bears", 1, 23),
        ("Vorinclex, Monstrous Raider", 0, 23),
        ("Solemnity", 0, 20),
    ] {
        supported(with);
        let mut t = TestGame::new(2);
        t.battlefield(P1, with);
        let ogre = t.battlefield(P0, "Gray Ogre");
        cast_text(
            &mut t,
            "Put a +1/+1 counter on target creature. If you do, you gain 3 life.",
            &[Entity::Object(ogre)],
        );
        assert_eq!(t.counters(ogre, counters::PLUS1), counters, "{with}");
        assert_eq!(t.life(P0), life, "{with}: {}", t.dump_log());
    }
}

#[test]
fn primal_surge_repeats_though_the_card_was_exiled_instead() {
    cr!("118.12", "608.2c", "614.6");
    interp!("if-you-do-holds-though-the-action-was-replaced");
    ruling!(
        "Primal Surge",
        "If you exile a permanent card that you can’t put onto the battlefield (such as an Aura with nothing legal to enchant)"
    );
    // "Exile the top card of your library. If it's a permanent card, you may put it onto the
    // battlefield. If you do, repeat this process." P1's Containment Priest exiles the
    // Grizzly Bears instead, and P0 goes on to the Forest and the card under it. An Aura
    // with nothing to enchant ends it.
    for (first, zone, goes_on) in [
        ("Grizzly Bears", Zone::Exile, true),
        ("Setessan Training", Zone::Exile, false),
    ] {
        let mut t = TestGame::new(2);
        if goes_on {
            t.battlefield(P1, "Containment Priest");
        }
        t.lands(P0, "Forest", 10);
        t.library_top(P0, "Lightning Bolt");
        let island = t.library_top(P0, "Island");
        let top = t.library_top(P0, first);
        let spell = t.hand(P0, "Primal Surge");
        for _ in 0..3 {
            t.answer_yes(P0, true);
        }
        t.cast(P0, spell).go();
        t.resolve();
        assert_eq!(t.zone(t.g.current(top)), zone, "{first}");
        assert_eq!(t.on_battlefield(t.g.current(island)), goes_on, "{first}");
        assert_eq!(t.in_exile("Lightning Bolt"), goes_on, "{first}");
    }
}

#[test]
fn an_opponent_who_accepts_tempt_with_immortality_does_though_the_card_is_exiled() {
    cr!("118.12", "614.6");
    interp!("if-you-do-holds-though-the-action-was-replaced");
    ruling!(
        "Tempt with Immortality",
        "Then, the effect happens again for you a number of times equal to the number of opponents who accepted."
    );
    // "Return a creature card from your graveyard to the battlefield. Each opponent may
    // return a creature card from their graveyard to the battlefield. For each opponent who
    // does, return a creature card from your graveyard to the battlefield." P1 accepts with
    // Containment Priest on the battlefield: every card is exiled, P0's second too.
    for (accepts, exiled) in [(false, 1), (true, 2)] {
        let mut t = TestGame::new(2);
        t.battlefield(P1, "Containment Priest");
        let mine = [
            t.graveyard(P0, "Grizzly Bears"),
            t.graveyard(P0, "Hill Giant"),
        ];
        t.graveyard(P1, "Gray Ogre");
        t.answer_yes(P1, accepts);
        t.lands(P0, "Swamp", 5);
        let spell = t.hand(P0, "Tempt with Immortality");
        t.set_step(P0, Step::PrecombatMain);
        t.cast(P0, spell).go();
        t.resolve_all();
        let gone = mine
            .iter()
            .filter(|c| t.zone(t.g.current(**c)) == Zone::Exile)
            .count();
        assert_eq!(gone, exiled, "accepts {accepts}");
        assert_eq!(t.in_exile("Gray Ogre"), accepts);
    }
}

/// Makes `card` its owner's commander, in a Commander game.
fn make_commander(t: &mut TestGame, card: ObjectId) {
    t.g.config.variant = game::Variant::Commander;
    t.g.obj_mut(card).is_commander = true;
}

/// P0 casts Planar Genesis with an extra pair of untapped Forests or none, `land` on top of
/// the library above three Grizzly Bears, putting `land` onto the battlefield if `put`.
/// Returns the game and the land's card.
fn planar_genesis(land: &str, extra: usize, put: bool) -> (TestGame, ObjectId) {
    let mut t = TestGame::new(2);
    t.lands(P0, "Forest", 1);
    t.lands(P0, "Island", 1);
    for _ in 0..3 {
        t.library_top(P0, "Grizzly Bears");
    }
    let card = t.library_top(P0, land);
    let spell = t.hand(P0, "Planar Genesis");
    t.set_step(P0, Step::PrecombatMain);
    t.cast(P0, spell).go();
    t.lands(P0, "Forest", extra);
    let taken = if put {
        vec![Entity::Object(card)]
    } else {
        vec![]
    };
    t.answer_choose(P0, &taken);
    t.answer_yes(P0, true);
    t.resolve_all();
    (t, card)
}

#[test]
fn planar_genesis_gives_no_card_for_a_land_that_replaces_its_own_entering() {
    cr!("118.12", "614.6");
    interp!("if-you-do-holds-though-the-action-was-replaced");
    supported("Planar Genesis");
    // "You may put a land card from among them onto the battlefield tapped. If you don't, put
    // a card from among them into your hand.": P0 chose to put the land, so gets no card,
    // whether Lotus Vale's own effect puts it onto the battlefield (two untapped lands to
    // sacrifice) or into the graveyard (none).
    for (land, extra, put, zone, hand) in [
        ("Forest", 0, true, Zone::Battlefield, 0),
        ("Lotus Vale", 2, true, Zone::Battlefield, 0),
        ("Lotus Vale", 0, true, Zone::Graveyard(P0), 0),
        ("Forest", 0, false, Zone::Hand(P0), 1),
    ] {
        let what = format!("{land} {extra} {put}");
        let (t, card) = planar_genesis(land, extra, put);
        assert_eq!(t.hand_size(P0), hand, "{what}: {}", t.dump_log());
        if put {
            assert_eq!(t.zone(t.g.current(card)), zone, "{what}");
        }
    }
}

#[test]
fn rulik_mons_makes_a_goblin_unless_a_card_got_onto_the_battlefield() {
    cr!("614.6", "608.2c");
    interp!("put-a-card-this-way-asks-where-it-went");
    ruling!(
        "Rulik Mons, Warren Chief",
        "you may choose not to put it onto the battlefield this way. In that case, you will create a 1/1 red Goblin creature token."
    );
    supported("Rulik Mons, Warren Chief");
    // "If you didn't put a card onto the battlefield this way, create a 1/1 red Goblin
    // creature token.": none for a land that entered, Lotus Vale put there by its own effect
    // included; one for a land declined, one that went to the graveyard (Lotus Vale with
    // nothing to sacrifice), and one exiled instead (Dryad Arbor with Containment Priest).
    for (land, lands, priest, yes, goblins) in [
        ("Forest", 0, false, true, 0),
        ("Forest", 0, false, false, 1),
        ("Lotus Vale", 2, false, true, 0),
        ("Lotus Vale", 0, false, true, 1),
        ("Dryad Arbor", 0, false, true, 0),
        ("Dryad Arbor", 0, true, true, 1),
    ] {
        let mut t = TestGame::new(2);
        let rulik = t.battlefield(P0, "Rulik Mons, Warren Chief");
        t.lands(P0, "Forest", lands);
        if priest {
            t.battlefield(P1, "Containment Priest");
        }
        let card = t.library_top(P0, land);
        t.set_step(P0, Step::BeginningOfCombat);
        t.answer_yes(P0, yes);
        t.answer_yes(P0, yes);
        t.attack(&[(rulik, Entity::Player(P1))], &[]);
        t.resolve_all();
        let what = format!("{land} {lands} {priest} {yes}");
        assert_eq!(
            t.named_on_battlefield("Goblin Token").len(),
            goblins,
            "{what}: {}",
            t.dump_log()
        );
        assert_eq!(t.on_battlefield(t.g.current(card)), goblins == 0, "{what}");
    }
}

#[test]
fn a_commander_put_into_the_command_zone_wasnt_put_into_the_hand_this_way() {
    cr!("903.9b", "614.6", "118.12", "603.12");
    interp!("put-a-card-this-way-asks-where-it-went");
    interp!("if-you-do-holds-though-the-action-was-replaced");
    // Adventure Awaits ("If you didn't put a card into your hand this way, draw a card."):
    // P0 takes the commander from their library, then puts it into the command zone instead.
    for command in [false, true] {
        let mut t = TestGame::new(2);
        t.lands(P0, "Forest", 2);
        for _ in 0..6 {
            t.library_top(P0, "Island");
        }
        let bears = t.library_top(P0, "Grizzly Bears");
        make_commander(&mut t, bears);
        let spell = t.hand(P0, "Adventure Awaits");
        t.set_step(P0, Step::PrecombatMain);
        t.answer_choose(P0, &[Entity::Object(bears)]);
        t.answer_yes(P0, command);
        t.cast(P0, spell).go();
        t.resolve_all();
        let zone = t.zone(t.g.current(bears));
        assert_eq!(zone == Zone::Command, command, "{}", t.dump_log());
        assert_eq!(t.hand_size(P0), 1, "{command}: {}", t.dump_log());
        assert_eq!(t.in_hand(P0, "Island"), command, "drew a card");
    }
    // "Return target creature to its owner's hand": "If you do" holds either way, "When you
    // do" only if it was returned there.
    for (clause, command, life) in [
        ("If you do", false, 23),
        ("If you do", true, 23),
        ("When you do", false, 23),
        ("When you do", true, 20),
    ] {
        let mut t = TestGame::new(2);
        let bears = t.battlefield(P0, "Grizzly Bears");
        make_commander(&mut t, bears);
        t.answer_yes(P0, command);
        let text =
            format!("Return target creature to its owner's hand. {clause}, you gain 3 life.");
        cast_text(&mut t, &text, &[Entity::Object(bears)]);
        let zone = t.zone(t.g.current(bears));
        assert_eq!(zone == Zone::Command, command);
        assert_eq!(t.life(P0), life, "{clause} {command}: {}", t.dump_log());
    }
}

#[test]
fn a_draw_replaced_by_underrealm_lich_was_started() {
    cr!("118.12", "603.12", "121.4");
    interp!("if-you-do-holds-though-the-action-was-replaced");
    supported("Underrealm Lich");
    // "Draw a card. If you do, ..." with a card drawn, with Underrealm Lich replacing the
    // draw ("instead look at the top three cards of your library, then put one into your
    // hand and the rest into your graveyard"), and with a draw P0 can't make (Narset, Parter
    // of Veils after a card drawn this turn).
    for (clause, lich, life) in [
        ("If you do", false, 23),
        ("If you do", true, 23),
        ("When you do", false, 23),
        ("When you do", true, 20),
    ] {
        let mut t = TestGame::new(2);
        if lich {
            t.battlefield(P0, "Underrealm Lich");
        }
        for _ in 0..5 {
            t.library_top(P0, "Island");
        }
        cast_text(
            &mut t,
            &format!("Draw a card. {clause}, you gain 3 life."),
            &[],
        );
        assert_eq!(t.hand_size(P0), 1);
        assert_eq!(t.life(P0), life, "{clause} {lich}: {}", t.dump_log());
    }
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Narset, Parter of Veils");
    t.library_top(P0, "Island");
    t.library_top(P0, "Island");
    for _ in 0..2 {
        cast_text(&mut t, "Draw a card. If you do, you gain 3 life.", &[]);
        assert_eq!(t.life(P0), 23, "only the first draw: {}", t.dump_log());
    }
}

#[test]
fn do_this_only_once_each_turn_counts_a_replaced_action() {
    cr!("603.2h", "118.12", "614.6");
    interp!("if-you-do-holds-though-the-action-was-replaced");
    ruling!(
        "Riveteers Ascendancy",
        "Once you have chosen to return a creature to the battlefield, further instances of sacrificing creatures the same turn will not cause the ability to trigger."
    );
    supported("Riveteers Ascendancy");
    supported("Irreverent Gremlin");
    // Riveteers Ascendancy with P1's Containment Priest: the creature card P0 chose to
    // return is exiled instead, and the second sacrifice doesn't trigger the ability.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Riveteers Ascendancy");
    t.battlefield(P1, "Containment Priest");
    let giants = [
        t.battlefield(P0, "Hill Giant"),
        t.battlefield(P0, "Hill Giant"),
    ];
    let first = t.graveyard(P0, "Grizzly Bears");
    let second = t.graveyard(P0, "Grizzly Bears");
    for (giant, bears) in giants.into_iter().zip([first, second]) {
        t.answer_targets(P0, &[Entity::Object(bears)]);
        t.answer_yes(P0, true);
        t.g.sacrifice(giant, P0);
        t.resolve_all();
    }
    assert_eq!(t.zone(t.g.current(first)), Zone::Exile, "{}", t.dump_log());
    assert_eq!(t.zone(second), Zone::Graveyard(P0), "{}", t.dump_log());
    // Irreverent Gremlin ("you may discard a card. If you do, draw a card. Do this only once
    // each turn.") with Underrealm Lich replacing the draw: P0 discards once.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Irreverent Gremlin");
    t.battlefield(P0, "Underrealm Lich");
    for _ in 0..8 {
        t.library_top(P0, "Island");
    }
    for _ in 0..3 {
        t.hand(P0, "Swamp");
    }
    for _ in 0..2 {
        t.answer_yes(P0, true);
        t.enter(P0, "Grizzly Bears");
        t.resolve_all();
    }
    let discarded = t.g.find_in_zone(Zone::Graveyard(P0), "Swamp").len();
    assert_eq!(discarded, 1, "{}", t.dump_log());
}

#[test]
fn when_you_do_after_the_human_became_an_angel_asks_about_the_sacrifice() {
    cr!("603.12", "118.12");
    interp!("if-you-do-holds-though-the-action-was-replaced");
    supported("Stensia Uprising");
    // Stensia Uprising: "create a 1/1 red Human creature token. Then if you control exactly
    // thirteen permanents, you may sacrifice this enchantment. When you do, it deals 7
    // damage to any target.": Divine Visitation makes the Human an Angel, which says nothing
    // about the sacrifice.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Stensia Uprising");
    t.battlefield(P0, "Divine Visitation");
    t.lands(P0, "Forest", 10);
    t.set_step(P0, Step::PostcombatMain);
    t.answer_yes(P0, true);
    t.answer_targets(P0, &[Entity::Player(P1)]);
    t.advance_to_step(Step::End);
    t.resolve_all();
    assert_eq!(
        t.named_on_battlefield("Angel Token").len(),
        1,
        "{}",
        t.dump_log()
    );
    assert_eq!(t.life(P1), 13, "{}", t.dump_log());
}

#[test]
fn a_commander_shuffled_into_its_owners_library_was_done_though_it_went_elsewhere() {
    cr!("118.12", "603.12", "903.9b");
    interp!("if-you-do-holds-though-the-action-was-replaced");
    for (clause, command, life) in [
        ("If you do", false, 23),
        ("If you do", true, 23),
        ("When you do", false, 23),
        ("When you do", true, 20),
    ] {
        let mut t = TestGame::new(2);
        let bears = t.battlefield(P0, "Grizzly Bears");
        make_commander(&mut t, bears);
        t.answer_yes(P0, command);
        let text =
            format!("Shuffle target creature into its owner's library. {clause}, you gain 3 life.");
        cast_text(&mut t, &text, &[Entity::Object(bears)]);
        let zone = t.zone(t.g.current(bears));
        assert_eq!(zone == Zone::Command, command);
        assert_eq!(t.life(P0), life, "{clause} {command}: {}", t.dump_log());
    }
}

/// `wolf`, a Young Wolf, dies, and its undying returns it before anything else resolves.
/// Returns the new Young Wolf.
fn undying_first(t: &mut TestGame, wolf: ObjectId) -> ObjectId {
    supported("Young Wolf");
    t.g.destroy(wolf, None);
    t.g.settle();
    while t.named_on_battlefield("Young Wolf").is_empty() {
        t.resolve();
    }
    t.named_on_battlefield("Young Wolf")[0]
}

#[test]
fn a_card_another_effect_returned_first_wasnt_returned_by_this_one() {
    cr!("118.12", "400.7", "702.93a");
    interp!("if-you-do-holds-though-the-action-was-replaced");
    ruling!(
        "Nim Deathmantle",
        "Even if you do, however, no card will be returned to the battlefield."
    );
    supported("Nim Deathmantle");
    // Both abilities are P0's; undying is put on the stack last and resolves first. The {4} is
    // paid, but the Deathmantle returned nothing, so it's attached to nothing. With the other
    // order, it returns the Wolf.
    let mut seen = Vec::new();
    for order in [vec![0, 1], vec![1, 0]] {
        let mut t = TestGame::new(2);
        let wolf = t.battlefield(P0, "Young Wolf");
        let nim = t.battlefield(P0, "Nim Deathmantle");
        let lands = t.lands(P0, "Wastes", 4);
        t.answer(P0, DecisionKind::Order, Answer::Indices(order));
        t.answer_yes(P0, true);
        let back = undying_first(&mut t, wolf);
        // Whether undying returned it (with its counter).
        let undying = t.counters(back, counters::PLUS1) == 1;
        t.resolve_all();
        assert!(t.on_battlefield(back));
        assert!(lands.iter().all(|l| t.obj(*l).tapped));
        let holder = (!undying).then_some(Entity::Object(back));
        assert_eq!(t.obj(nim).attached_to, holder, "{}", t.dump_log());
        seen.push(undying);
    }
    seen.sort();
    assert_eq!(seen, vec![false, true]);
}

#[test]
fn grave_betrayal_doesnt_change_a_creature_undying_returned() {
    cr!("400.7", "603.7c");
    ruling!(
        "Grave Betrayal",
        "If the creature card leaves the graveyard before the delayed triggered ability resolves, it won't return to the battlefield."
    );
    supported("Grave Betrayal");
    let mut t = TestGame::new(2);
    let wolf = t.battlefield(P1, "Young Wolf");
    t.battlefield(P0, "Grave Betrayal");
    t.set_step(P0, Step::PostcombatMain);
    let back = undying_first(&mut t, wolf);
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert!(t.on_battlefield(back));
    let o = t.obj_now(back);
    assert_eq!(o.controller, P1);
    assert_eq!(
        o.chars.colors,
        ColorSet::single(Color::Green),
        "{}",
        t.dump_log()
    );
    assert_eq!(t.pt(back), (2, 2));
}

#[test]
fn an_opponent_whose_land_was_exiled_instead_did_put_one_for_kynaios_and_tiro() {
    cr!("118.12", "614.6");
    interp!("if-you-do-holds-though-the-action-was-replaced");
    supported("Kynaios and Tiro of Meletis");
    // "Each player may put a land card from their hand onto the battlefield, then each
    // opponent who didn't draws a card": Containment Priest exiles P1's Dryad Arbor, but P1
    // chose to put it, so P1 draws no card. P2, who puts none, does.
    for priest in [false, true] {
        let mut t = TestGame::new(3);
        t.battlefield(P0, "Kynaios and Tiro of Meletis");
        if priest {
            t.battlefield(P0, "Containment Priest");
        }
        let arbor = t.hand(P1, "Dryad Arbor");
        t.hand(P2, "Forest");
        let (one, two) = (t.hand_size(P1), t.hand_size(P2));
        t.answer_yes(P0, false)
            .answer_yes(P1, true)
            .answer_yes(P2, false);
        t.answer_choose(P1, &[Entity::Object(arbor)]);
        t.set_step(P0, Step::PostcombatMain);
        t.advance_to(P0, Step::End);
        t.resolve_all();
        assert_eq!(t.in_exile("Dryad Arbor"), priest);
        assert_eq!(t.hand_size(P1), one - 1, "{priest}: {}", t.dump_log());
        assert_eq!(t.hand_size(P2), two + 1, "{priest}");
    }
}
