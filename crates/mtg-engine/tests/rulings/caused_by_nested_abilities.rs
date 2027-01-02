//! What causes an event when one spell or ability is paid for, or resolves, in the middle of
//! another (register `modified-event-caused-only-by-a-resolving-spell-or-ability`): the innermost
//! one, whoever controls the others. A mana ability activated to pay for a spell isn't the
//! spell; one activated while a spell or ability resolves isn't that spell or ability; and a
//! triggered mana ability isn't the mana ability it triggered from (CR 109.4a, 605.4a).

use mtg_engine::decision::Answer;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

fn obj(id: ObjectId) -> Entity {
    Entity::Object(id)
}

/// P1's permanent `name`, which P0's Annex ("You control enchanted land.") has P0 control.
fn annexed(t: &mut TestGame, name: &str) -> ObjectId {
    let land = t.battlefield(P1, name);
    let annex = t.battlefield(P0, "Annex");
    assert!(t.g.attach(annex, obj(land)));
    t.settle();
    assert_eq!(t.obj_now(land).controller, P0);
    land
}

/// Rain of Gore: "If a spell or ability would cause its controller to gain life, that player
/// loses that much life instead."
#[test]
fn a_mana_ability_activated_while_another_players_ability_resolves_gives_its_own_life() {
    cr!("109.4a", "605.3b", "608.2g", "614.1a");
    interp!("modified-event-caused-only-by-a-resolving-spell-or-ability");
    // P1's Mana Leak resolves, and P0 pays {3} with two Forests and Pristine Talisman ("{T}: Add
    // {C}. You gain 1 life."): the Talisman's ability would cause P0, its controller, to gain
    // life. Mana Leak's controller is P1.
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.battlefield(P1, "Rain of Gore");
    t.lands(P0, "Forest", 1);
    let elves = t.hand(P0, "Llanowar Elves");
    t.cast(P0, elves).go();
    t.lands(P0, "Forest", 2);
    t.battlefield(P0, "Pristine Talisman");
    t.lands(P1, "Island", 2);
    let leak = t.hand(P1, "Mana Leak");
    let spell = t.g.current(elves);
    t.cast(P1, leak).target(spell).go();
    t.answer_yes(P0, true);
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Llanowar Elves").len(), 1);
    assert_eq!(t.life(P0), 19, "{}", t.dump_log());
    // P0's Ice Cave ("Whenever a player casts a spell, any other player may pay that spell's
    // mana cost. If a player does, counter the spell.") resolves, and P1 pays {R} for P0's Shock
    // with Grove of the Burnwillows ("{T}: Add {R} or {G}. Each opponent gains 1 life."): P1's
    // ability gives P0 the life, so its controller isn't the player who gains it, though Ice
    // Cave's is.
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.battlefield(P0, "Rain of Gore");
    t.battlefield(P0, "Ice Cave");
    t.lands(P0, "Mountain", 1);
    t.battlefield(P1, "Grove of the Burnwillows");
    let shock = t.hand(P0, "Shock");
    t.cast(P0, shock).target(P1).go();
    t.answer_yes(P1, true);
    t.resolve_all();
    assert!(t.in_graveyard(P0, "Shock"));
    assert_eq!(
        (t.life(P0), t.life(P1)),
        (21, 20),
        "Shock countered: {}",
        t.dump_log()
    );
}

/// What a player discards or sacrifices to their own mana ability while another spell or ability
/// resolves, that one doesn't cause them to discard or sacrifice.
#[test]
fn discards_and_sacrifices_to_ones_own_mana_ability_as_something_else_resolves() {
    cr!("109.4a", "605.3b", "608.2g");
    interp!("modified-event-caused-only-by-a-resolving-spell-or-ability");
    ruling!(
        "Tajuru Preserver",
        "You may still sacrifice permanents to pay the costs of spells you cast and abilities you activate"
    );
    /// P1's Mana Leak on P0's Llanowar Elves, which P0 pays for with `cards` or permanents.
    fn leak_paid_with(t: &mut TestGame, paid: &[ObjectId]) {
        let elves = t.hand(P0, "Llanowar Elves");
        t.cast(P0, elves).go();
        t.lands(P1, "Island", 2);
        let leak = t.hand(P1, "Mana Leak");
        let spell = t.g.current(elves);
        t.cast(P1, leak).target(spell).go();
        t.answer_yes(P0, true);
        for id in paid {
            t.answer_choose(P0, &[obj(*id)]);
        }
        t.resolve();
        t.settle();
    }
    // Skirge Familiar ("Discard a card: Add {B}."): "When a spell or ability an opponent controls
    // causes you to discard this card, it deals 4 damage to any target.", "If a spell or ability
    // an opponent controls causes you to discard this card, put it onto the battlefield instead
    // ...", and Spiritual Focus's "Whenever a spell or ability an opponent controls causes you to
    // discard a card, you gain 2 life and you may draw a card."
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.battlefield(P0, "Skirge Familiar");
    t.battlefield(P0, "Spiritual Focus");
    t.lands(P0, "Forest", 1);
    let cards = ["Guerrilla Tactics", "Loxodon Smiter", "Swamp"].map(|n| t.hand(P0, n));
    leak_paid_with(&mut t, &cards);
    assert!(t.in_graveyard(P0, "Guerrilla Tactics"));
    assert!(t.in_graveyard(P0, "Loxodon Smiter"));
    // The Elves alone.
    assert_eq!(t.stack_len(), 1, "{}", t.dump_log());
    // Ashnod's Altar ("Sacrifice a creature: Add {C}{C}.") with Tajuru Preserver ("Spells and
    // abilities your opponents control can't cause you to sacrifice permanents.").
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.battlefield(P0, "Tajuru Preserver");
    t.battlefield(P0, "Ashnod's Altar");
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.lands(P0, "Forest", 2);
    leak_paid_with(&mut t, &[bears]);
    assert!(t.in_graveyard(P0, "Grizzly Bears"));
    assert_eq!(t.stack_len(), 1, "{}", t.dump_log());
    // The Master, Multiplied ("Triggered abilities you control can't cause you to sacrifice or
    // exile creature tokens you control.") as Eye of Vecna's triggered ability ("you may pay {2}")
    // resolves.
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.battlefield(P0, "The Master, Multiplied");
    t.battlefield(P0, "Ashnod's Altar");
    t.lands(P0, "Plains", 2);
    let alarm = t.hand(P0, "Raise the Alarm");
    t.cast(P0, alarm).go();
    t.resolve_all();
    let soldiers = t.named_on_battlefield("Soldier Token");
    t.battlefield(P0, "Eye of Vecna");
    t.advance_to(P1, Step::Upkeep);
    for land in t.named_on_battlefield("Plains") {
        t.g.sacrifice(land, P0);
    }
    t.advance_to(P0, Step::Upkeep);
    t.settle();
    assert_eq!((soldiers.len(), t.stack_len()), (2, 1));
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[obj(soldiers[0])]);
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Soldier Token"), [soldiers[1]]);
    assert_eq!(t.life(P0), 18, "{}", t.dump_log());
}

/// Firesong and Sunspeaker: "Whenever a white instant or sorcery spell causes you to gain life,
/// Firesong and Sunspeaker deals 3 damage to target creature or player."
#[test]
fn a_mana_ability_activated_to_pay_for_a_white_instant_isnt_the_instant() {
    cr!("601.2g", "605.3b", "603.2");
    interp!("modified-event-caused-only-by-a-resolving-spell-or-ability");
    ruling!(
        "Firesong and Sunspeaker",
        "A spell causes you to gain life if its cost or effect instructs you to gain life"
    );
    // P0 pays for Boros Charm ({R}{W}) with a Plains and Grove of the Burnwillows, whose
    // ability, not the Charm's cost, gives P1 1 life.
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.battlefield(P1, "Firesong and Sunspeaker");
    t.lands(P0, "Plains", 1);
    t.battlefield(P0, "Grove of the Burnwillows");
    let charm = t.hand(P0, "Boros Charm");
    t.cast(P0, charm).modes(&[0]).target(P1).go();
    t.settle();
    assert_eq!(t.life(P1), 21);
    assert_eq!(t.stack_len(), 1, "{}", t.dump_log());
}

/// Sacred Ground: "Whenever a spell or ability an opponent controls causes a land to be put into
/// your graveyard from the battlefield, return that card to the battlefield."
#[test]
fn a_land_sacrificed_for_offering_or_to_a_mana_ability_was_put_there_by_it() {
    cr!("601.2h", "605.3b", "702.48a", "603.2");
    interp!("modified-event-caused-only-by-a-resolving-spell-or-ability");
    // P0 casts Blast-Furnace Hellkite with artifact offering ("You may cast this spell as though
    // it had flash by sacrificing an artifact ..."), sacrificing P1's Seat of the Synod.
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.battlefield(P1, "Sacred Ground");
    let seat = annexed(&mut t, "Seat of the Synod");
    t.lands(P0, "Mountain", 9);
    let hellkite = t.hand(P0, "Blast-Furnace Hellkite");
    t.answer(
        P0,
        DecisionKind::Entities,
        Answer::Entities(vec![obj(seat)]),
    );
    t.cast(P0, hellkite)
        .method(CastMethod::Keyword(KeywordKind::Offering))
        .go();
    t.settle();
    // Sacred Ground's ability is above the Hellkite.
    assert_eq!(t.stack_len(), 2, "{}", t.dump_log());
    t.resolve();
    let back = t.named_on_battlefield("Seat of the Synod");
    assert_eq!(back.len(), 1);
    assert_eq!(t.obj_now(back[0]).controller, P1);
    // Squandered Resources: "Sacrifice a land: Add one mana of any type the sacrificed land could
    // produce."
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.battlefield(P1, "Sacred Ground");
    let mountain = annexed(&mut t, "Mountain");
    let resources = t.battlefield(P0, "Squandered Resources");
    t.answer_choose(P0, &[obj(mountain)]);
    t.activate(P0, resources, 0, &[]).unwrap();
    t.resolve_all();
    let back = t.named_on_battlefield("Mountain");
    assert_eq!(back.len(), 1, "{}", t.dump_log());
    assert_eq!(t.obj_now(back[0]).controller, P1);
}

/// A card discarded or milled as a cost, and shuffled into a library instead: Psychogenic Probe
/// ("Whenever a spell or ability causes a player to shuffle their library, this artifact deals 2
/// damage to that player.").
#[test]
fn a_card_discarded_or_milled_as_a_cost_is_shuffled_in_by_that_ability() {
    cr!("118.1", "602.2b", "605.3b", "614.6");
    interp!("modified-event-caused-only-by-a-resolving-spell-or-ability");
    // "Discard a card: Add {B}.", a mana ability, and "{T}, Mill a card: Add {C}.", which isn't
    // one (CR 605.1a).
    for (name, stack) in [("Skirge Familiar", 0), ("Millikin", 1)] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        t.battlefield(P1, "Psychogenic Probe");
        let source = t.battlefield(P0, name);
        let colossus = if name == "Millikin" {
            t.library_top(P0, "Darksteel Colossus")
        } else {
            let c = t.hand(P0, "Darksteel Colossus");
            t.answer_choose(P0, &[obj(c)]);
            c
        };
        t.activate(P0, source, 0, &[]).unwrap();
        assert_eq!(t.stack_len(), stack, "{name}");
        assert!(matches!(t.zone(t.g.current(colossus)), Zone::Library(p) if p == P0));
        t.resolve_all();
        assert_eq!(t.life(P0), 18, "{name}: {}", t.dump_log());
    }
}

/// Lifelink's life from damage a spell or ability deals is life that spell or ability causes
/// its controller to gain (Firesong and Sunspeaker's ruling; CR 702.15b), so Rain of Gore turns
/// it around; from combat damage it isn't.
#[test]
fn life_from_the_lifelink_damage_a_spell_or_a_triggered_mana_ability_deals() {
    cr!("605.4a", "702.15b", "614.1a");
    interp!("modified-event-caused-only-by-a-resolving-spell-or-ability");
    ruling!(
        "Firesong and Sunspeaker",
        "If a spell's cost or effect instructs a source with lifelink you control to deal damage, that spell causes that life gain as well."
    );
    ruling!(
        "Rain of Gore",
        "This does not apply to life gain caused by combat damage from a creature with lifelink."
    );
    // P0's Shock with Soulfire Grand Master's lifelink, then the Grand Master's own attack.
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.battlefield(P1, "Rain of Gore");
    let master = t.battlefield(P0, "Soulfire Grand Master");
    t.lands(P0, "Mountain", 1);
    let shock = t.hand(P0, "Shock");
    t.cast(P0, shock).target(P1).go();
    t.resolve_all();
    assert_eq!((t.life(P0), t.life(P1)), (18, 18), "{}", t.dump_log());
    t.attack(&[(master, Entity::Player(P1))], &[]);
    assert_eq!((t.life(P0), t.life(P1)), (20, 16), "{}", t.dump_log());
    // P1's Overabundance ("Whenever a player taps a land for mana, that player adds one mana of
    // any type that land produced, and this enchantment deals 1 damage to the player."), a
    // creature with lifelink (Opalescence, Lifelink), deals its damage as P0 taps a Forest to
    // cast a spell: P1's ability causes P1's life, not P0's spell or the Forest's ability.
    for (rain, life) in [(true, 19), (false, 21)] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        if rain {
            t.battlefield(P0, "Rain of Gore");
        }
        t.battlefield(P1, "Opalescence");
        let overabundance = t.battlefield(P1, "Overabundance");
        let lifelink = t.battlefield(P1, "Lifelink");
        t.g.recompute();
        assert!(t.g.attach(lifelink, obj(overabundance)));
        t.settle();
        t.lands(P0, "Forest", 1);
        let elves = t.hand(P0, "Llanowar Elves");
        t.cast(P0, elves).go();
        assert_eq!(
            (t.life(P0), t.life(P1)),
            (19, life),
            "Rain of Gore {rain}: {}",
            t.dump_log()
        );
    }
}
