//! cards7-history: what counts for the abilities that ask who or what caused an event, and how
//! often they trigger: random acts (Chira), causes (Sahir, The Madcap Jester), damage as it was
//! dealt (Matoc), names of what is cast and activated (Kai Winn), and what happened this turn or
//! game in less usual ways (La Forge, First Contact, The Weaver King, H.M.S. Bounty).

use super::basic_effects_common::oracle_card;
use super::history_7::{play, put, P1P1};
use super::history_7_grants::{chira, custom_artifact, times};
use super::libraries_7::{casts, find_all, rich};
use super::structure_seed_common::{block, count_named, declare};
use mtg_engine::ability::{Ability, AbilityKind};
use mtg_engine::decision::{Action, Answer};
use mtg_engine::events::{Event, MoveCause};
use mtg_engine::game::GameConfig;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// Attacks with these in P0's current turn, up to the combat damage.
fn attack(t: &mut TestGame, attackers: &[(ObjectId, Entity)]) {
    t.advance_to(P0, Step::BeginningOfCombat);
    declare(t, attackers);
    t.advance_to(P0, Step::CombatDamage);
    t.resolve_all();
}

/// Puts an artifact with this ability onto `p`'s battlefield and activates it.
fn use_artifact(t: &mut TestGame, p: PlayerId, text: &str, targets: &[Entity]) {
    let a = t.custom(p, custom_artifact(text), Zone::Battlefield);
    t.activate(p, a, 0, targets).unwrap();
}

/// How many times `p` flipped a coin this turn.
fn flips(t: &TestGame, p: PlayerId) -> u32 {
    let flipped = |e: &&Event| matches!(e, Event::CoinFlipped { player, .. } if *player == p);
    t.g.turn_events.iter().filter(flipped).count() as u32
}

// --- Chira, All In ------------------------------------------------------------------------

#[test]
fn chira_costs_with_dice_and_cards_discarded_at_random() {
    cr!("118.1", "602.2b", "601.2h", "603.2");
    interp!("random-acts-of-costs-count");
    ruling!(
        "Clay Golem",
        "which may cause abilities of other permanents to trigger"
    );
    // "{6}, Roll a d8: ...": as for any ability that triggers on a roll.
    let (mut t, c) = chira();
    t.battlefield(P0, "Brazen Dwarf");
    let golem = t.battlefield(P0, "Clay Golem");
    rich(&mut t, P0);
    t.activate(P0, golem, 0, &[]).unwrap();
    t.settle();
    assert_eq!(t.stack_len(), 3, "both above the ability paid for");
    t.g.resolve_top();
    t.g.resolve_top();
    assert_eq!((times(&t, c), t.life(P1)), (1, 19));
    // "Discard a card at random: ...".
    let (mut t, _) = chira();
    let bully = t.battlefield(P0, "Barbarian Bully");
    t.hand(P0, "Opt");
    t.activate(P0, bully, 0, &[]).unwrap();
    t.settle();
    assert_eq!(t.stack_len(), 2);
    // "As an additional cost to cast this spell, discard X cards at random": none, or two.
    for (x, triggers) in [(0, 0), (2, 1)] {
        let (mut t, _) = chira();
        rich(&mut t, P0);
        for _ in 0..3 {
            t.hand(P0, "Opt");
        }
        let d = t.hand(P0, "Devastating Dreams");
        t.cast(P0, d).x(x).go();
        t.settle();
        assert_eq!(
            (t.stack_len(), t.hand_size(P0)),
            (1 + triggers, 3 - x as usize)
        );
    }
    // An opponent's "Ward—Discard a card at random", paid by you.
    let (mut t, c) = chira();
    let a = t.battlefield(P1, "Alpharael, Stonechosen");
    t.hand(P0, "Opt");
    casts(&mut t, P0, "Lightning Bolt", Some(a.into()));
    t.answer_yes(P0, true);
    t.resolve_all();
    assert_eq!((times(&t, c), t.on_battlefield(a)), (1, false));
}

#[test]
fn chira_each_of_several_flips_or_rolls_one_after_another() {
    cr!("603.2c", "705.2", "706.2", "608.2f", "702.24a");
    interp!("cost-for-each-age-counter-is-one-event");
    ruling!(
        "Edgar, King of Figaro",
        "If an effect tells you to flip multiple coins at once"
    );
    // "Flip a coin until you lose a flip." Edgar has you win the first.
    let (mut t, c) = chira();
    t.battlefield(P0, "Edgar, King of Figaro");
    let cat = t.enter(P0, "Crazed Firecat");
    t.resolve_all();
    let n = flips(&t, P0);
    assert!(n >= 2);
    assert_eq!((times(&t, c), t.counters(cat, P1P1)), (n, n - 1));
    // "... or choose to stop flipping": after the second.
    let (mut t, c) = chira();
    t.battlefield(P0, "Edgar, King of Figaro");
    let giant = t.battlefield(P1, "Hill Giant");
    casts(&mut t, P0, "Fiery Gambit", Some(giant.into()));
    t.answer_yes(P0, true);
    t.answer_yes(P0, false);
    t.resolve_all();
    assert_eq!((flips(&t, P0), times(&t, c)), (2, 2));
    // "Repeat this process": yours each time, not the opponent's of the same time.
    let (mut t, c) = chira();
    play(&mut t, P0, "Mana Clash", Some(P1.into()));
    let n = flips(&t, P0);
    assert_eq!((flips(&t, P1), times(&t, c)), (n, n));
    // "You decide whether to flip again", for twice the stakes; then it's the opponent's to say.
    let (mut t, c) = chira();
    t.g.dice.loaded_coins.extend([true, true, false]);
    t.answer_yes(P0, true);
    t.answer_yes(P0, true);
    t.answer_yes(P1, false);
    play(&mut t, P0, "Game of Chaos", Some(P1.into()));
    assert_eq!((t.life(P0), t.life(P1)), (19, 21));
    assert_eq!((flips(&t, P0), times(&t, c)), (3, 3));
    // "That many times or until you lose a flip, whichever comes first".
    let (mut t, c) = chira();
    t.g.dice.loaded_coins.extend([true; 3]);
    t.answer(P0, DecisionKind::Number, Answer::Number(3));
    play(&mut t, P0, "Squee's Revenge", None);
    assert_eq!(t.hand_size(P0), 6);
    assert_eq!((flips(&t, P0), times(&t, c)), (3, 3));
    // "Unless you pay {3} and repeat this process".
    let (mut t, c) = chira();
    rich(&mut t, P0);
    t.g.dice.loaded_coins.extend([false, false, true]);
    let scales = t.battlefield(P0, "Crooked Scales");
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.answer_yes(P0, true);
    t.answer_yes(P0, true);
    t.activate(P0, scales, 0, &[bears.into(), c.into()])
        .unwrap();
    t.resolve_all();
    assert!(!t.on_battlefield(bears));
    assert_eq!((flips(&t, P0), times(&t, c)), (3, 3));
    // A coin for each of two age counters, at once (702.24a).
    let (mut t, c) = chira();
    let m = t.battlefield(P0, "Karplusan Minotaur");
    put(&mut t, m, "age", 1);
    t.advance_to(P1, Step::PrecombatMain);
    t.advance_to(P0, Step::Upkeep);
    t.answer_yes(P0, true);
    t.resolve_all();
    assert_eq!((flips(&t, P0), times(&t, c)), (2, 1));
    // For each of two creatures, at once (608.2f): with Edgar you win both.
    let (mut t, c) = chira();
    t.battlefield(P0, "Edgar, King of Figaro");
    t.g.dice.loaded_coins.extend([false; 2]);
    let giants = [P0, P0, P1, P1].map(|p| t.battlefield(p, "Hill Giant"));
    t.advance_to(P0, Step::BeginningOfCombat);
    declare(&mut t, &[(giants[0], P1.into()), (giants[1], P1.into())]);
    block(
        &mut t,
        P1,
        &[(giants[2], giants[0]), (giants[3], giants[1])],
    );
    t.advance_to(P0, Step::DeclareBlockers);
    play(&mut t, P0, "Fighting Chance", None);
    assert_eq!((flips(&t, P0), times(&t, c)), (2, 1));
    t.advance_to(P0, Step::EndOfCombat);
    assert_eq!(
        giants.map(|g| t.on_battlefield(g)),
        [true, true, false, false]
    );
    // Five coins at once.
    let (mut t, c) = chira();
    let ral = t.battlefield(P0, "Ral Zarek");
    put(&mut t, ral, "loyalty", 10);
    t.activate(P0, ral, 2, &[]).unwrap();
    t.resolve_all();
    assert_eq!((flips(&t, P0), times(&t, c)), (5, 1));
    // "You may roll again."
    let (mut t, c) = chira();
    let delina = t.battlefield(P0, "Delina, Wild Mage");
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.g.dice.loaded.extend([16, 17, 3]);
    t.answer_targets(P0, &[bears.into()]);
    for _ in 0..2 {
        t.answer_yes(P0, true);
    }
    t.advance_to(P0, Step::BeginningOfCombat);
    declare(&mut t, &[(delina, P1.into())]);
    t.advance_to(P0, Step::DeclareAttackers);
    t.resolve_all();
    assert_eq!(times(&t, c), 3);
}

#[test]
fn chira_dice_that_the_rules_have_you_roll() {
    cr!("706.7", "901.9d", "701.52a");
    ruling!(
        "Clay Golem",
        "rolling the planar die will cause any ability that triggers"
    );
    let mut t = TestGame::with_config(2, GameConfig::planechase_game());
    let c = t.battlefield(P0, "Chira, All In");
    t.battlefield(P0, "Clay Golem");
    planechase::roll_planar_die(&mut t.g, P0);
    t.resolve_all();
    assert_eq!(times(&t, c), 1);
    planechase::roll_planar_die(&mut t.g, P1);
    t.resolve_all();
    assert_eq!(times(&t, c), 1);
    // Rolling to visit your Attractions as your first main phase begins.
    let (mut t, c) = chira();
    t.battlefield(P0, "Balloon Stand");
    t.advance_to(P1, Step::PrecombatMain);
    t.advance_to(P0, Step::PrecombatMain);
    t.settle();
    let named = |o: &ObjectId| t.g.obj(*o).chars.name.contains("Chira");
    let source = |s: &ObjectId| match &t.g.obj(*s).stack.as_ref().unwrap().kind {
        object::StackKind::Triggered { source, .. } => Some(*source),
        _ => None,
    };
    let chiras = t.g.stack.iter().filter_map(source).filter(|o| named(o));
    assert_eq!(chiras.count(), 1);
    t.resolve_all();
    assert_eq!(times(&t, c), 1);
}

#[test]
fn chira_targets_and_modes_however_they_are_worded() {
    cr!("603.3c", "603.3d", "601.2c", "707.10");
    interp!("random-acts-of-costs-count");
    // "It fights target creature an opponent controls chosen at random": with one, and none.
    for giants in [1, 0] {
        let (mut t, c) = chira();
        for _ in 0..giants {
            t.battlefield(P1, "Hill Giant");
        }
        t.enter(P0, "Scab-Clan Giant");
        t.resolve_all();
        assert_eq!(times(&t, c), giants);
    }
    // "Choose one at random —", in a Saga's chapter and elsewhere.
    for name in ["Summon: Magus Sisters", "Outlaws' Merriment"] {
        let (mut t, c) = chira();
        t.enter(P0, name);
        t.advance_to(P1, Step::PrecombatMain);
        t.advance_to(P0, Step::Upkeep);
        t.resolve_all();
        assert_eq!(t.counters(c, P1P1), 1, "{name}");
    }
    // "Choose one at random. If you discarded a card this turn, you choose one instead."
    for (discarded, n) in [(false, 1), (true, 0)] {
        let (mut t, c) = chira();
        let mary = t.battlefield(P0, "Typhoid Mary, Fractured");
        if discarded {
            let h = t.hand(P0, "Opt");
            t.g.discard(P0, h, None);
        }
        t.advance_to(P0, Step::BeginningOfCombat);
        declare(&mut t, &[(mary, P1.into())]);
        t.advance_to(P0, Step::DeclareAttackers);
        t.resolve_all();
        // (One of its modes makes a Treasure too.)
        assert_eq!(t.counters(c, P1P1), n);
    }
    // "Reselect targets for both of them at random": one instruction.
    let (mut t, c) = chira();
    let s = casts(&mut t, P1, "Shock", Some(P1.into()));
    casts(&mut t, P0, "Chef's Kiss", Some(s.into()));
    t.resolve();
    t.g.resolve_top();
    assert_eq!(times(&t, c), 1);
    // Two targets chosen at random at once (no card has more than one).
    let (mut t, c) = chira();
    let bears = [(); 3].map(|()| t.battlefield(P1, "Grizzly Bears"));
    let mut d = custom_artifact(
        "{T}: ~ deals 1 damage to each of two target creatures an opponent controls.",
    );
    for a in &mut d.faces[0].chars.abilities {
        let mut def = (**a).clone();
        if let AbilityKind::Activated(act) = &mut def.kind {
            act.body.targets[0].random = true;
        }
        *a = Ability::new(def);
    }
    let a = t.custom(P0, d, Zone::Battlefield);
    t.activate(P0, a, 0, &[]).unwrap();
    t.resolve_all();
    let hit = |o: &&ObjectId| t.g.obj(**o).damage == 1;
    assert_eq!((times(&t, c), bears.iter().filter(hit).count()), (1, 2));
    // Neither a target nor a mode: an opponent, a counter, a number.
    let (mut t, c) = chira();
    t.battlefield(P0, "Vial Smasher the Fierce");
    t.battlefield(P0, "Crystalline Giant");
    let s = casts(&mut t, P1, "Shock", Some(P1.into()));
    play(&mut t, P0, "Tibalt's Trickery", Some(s.into()));
    t.advance_to(P0, Step::BeginningOfCombat);
    t.resolve_all();
    assert_eq!(times(&t, c), 0);
    // An opponent's ability.
    let (mut t, _) = chira();
    let pilot = t.battlefield(P1, "Goblin Test Pilot");
    t.activate(P1, pilot, 0, &[]).unwrap();
    t.settle();
    assert_eq!(t.stack_len(), 1);
}

#[test]
fn chira_discards_that_effects_instruct() {
    cr!("701.9b", "603.2c", "608.2c", "608.2d");
    let hand = |n| {
        let (mut t, c) = chira();
        for _ in 0..n {
            t.hand(P0, "Opt");
        }
        (t, c)
    };
    // Two instructions, each for a card at random; or the second for a card you choose.
    for (name, n) in [("Flay", 2), ("Stupor", 1)] {
        let (mut t, c) = hand(2);
        t.advance_to(P1, Step::PrecombatMain);
        play(&mut t, P1, name, Some(P0.into()));
        assert_eq!((times(&t, c), t.hand_size(P0)), (n, 0), "{name}");
    }
    // A card revealed at random, then discarded: that card.
    let (mut t, c) = hand(1);
    let wand = t.battlefield(P1, "Wand of Ith");
    rich(&mut t, P1);
    t.advance_to(P1, Step::PrecombatMain);
    let cards = t.hand_size(P0);
    t.answer_yes(P0, false);
    t.activate(P1, wand, 0, &[P0.into()]).unwrap();
    t.resolve_all();
    assert_eq!((times(&t, c), t.hand_size(P0)), (0, cards - 1));
    // "Then that player discards a creature card at random."
    let (mut t, c) = hand(1);
    let bears = t.hand(P0, "Grizzly Bears");
    let rag = t.battlefield(P1, "Rag Man");
    rich(&mut t, P1);
    t.advance_to(P1, Step::PrecombatMain);
    t.activate(P1, rag, 0, &[P0.into()]).unwrap();
    t.resolve_all();
    assert_eq!((times(&t, c), t.zone(bears)), (1, Zone::Graveyard(P0)));
    // Put on top of your library instead of into your graveyard, they're discarded.
    let (mut t, c) = hand(0);
    t.battlefield(P0, "Library of Leng");
    t.answer_yes(P0, true);
    play(&mut t, P0, "Goblin Lore", None);
    assert_eq!(times(&t, c), 1);
    // "Sacrifice it unless you discard a card at random": with a card, and without one.
    for n in [1, 0] {
        let (mut t, c) = hand(n);
        let m = t.enter(P0, "Minotaur Explorer");
        t.answer_yes(P0, true);
        t.resolve_all();
        assert_eq!((times(&t, c), t.on_battlefield(m)), (n, n == 1));
    }
    // "You may repeat this process any number of times."
    let (mut t, c) = hand(0);
    for _ in 0..3 {
        t.hand(P0, "Forest");
    }
    t.battlefield(P0, "Spellbook");
    let kindle = t.hand(P0, "Kindle the Carnage");
    rich(&mut t, P0);
    t.cast(P0, kindle).go();
    t.answer_yes(P0, true);
    t.answer_yes(P0, false);
    t.resolve_all();
    assert_eq!((times(&t, c), t.hand_size(P0)), (2, 1));
}

#[test]
fn chira_players_discarding_at_random_together() {
    cr!("603.2c", "701.9b", "101.2");
    // "Each player draws three cards, then discards three cards at random": you do so once,
    // whoever's turn it is.
    for caster in [P0, P1] {
        let (mut t, c) = chira();
        t.advance_to(caster, Step::PrecombatMain);
        let had = t.g.player(P0).graveyard.len();
        play(&mut t, caster, "Burning Inquiry", None);
        let spell = usize::from(caster == P0);
        assert_eq!(t.g.player(P0).graveyard.len(), had + 3 + spell);
        assert_eq!(times(&t, c), 1);
    }
    // "Each player draws two cards, then discards a card at random", or one they choose.
    let (mut t, c) = chira();
    t.enter(P1, "Noggle Ransacker");
    t.resolve_all();
    assert_eq!((times(&t, c), t.hand_size(P0)), (1, 1));
    let (mut t, c) = chira();
    let broker = t.battlefield(P0, "Lore Broker");
    t.activate(P0, broker, 0, &[]).unwrap();
    t.resolve_all();
    assert_eq!((times(&t, c), t.g.player(P0).graveyard.len()), (0, 1));
    // A number of cards of their own for each player (no card has them do so at random).
    for (at_random, n) in [(" at random", 1), ("", 0)] {
        let (mut t, c) = chira();
        t.battlefield(P1, "Grizzly Bears");
        for p in [P0, P1] {
            t.hand(p, "Opt");
            t.hand(p, "Shock");
        }
        let text = format!(
            "{{T}}: Each player discards a card{at_random} for each creature they control."
        );
        use_artifact(&mut t, P0, &text, &[]);
        t.resolve_all();
        let hands = [P0, P1].map(|p| t.hand_size(p));
        assert_eq!((times(&t, c), hands), (n, [1, 1]));
    }
    // "Spells and abilities your opponents control can't cause you to discard cards."
    for (tamiyo, n) in [(false, 1), (true, 0)] {
        let (mut t, c) = chira();
        if tamiyo {
            t.battlefield(P0, "Tamiyo, Collector of Tales");
        }
        for _ in 0..3 {
            t.hand(P0, "Opt");
        }
        t.advance_to(P1, Step::PrecombatMain);
        play(&mut t, P1, "Hymn to Tourach", Some(P0.into()));
        assert_eq!((times(&t, c), t.hand_size(P0)), (n, 3 - 2 * n as usize));
    }
}

// --- Kai Winn, Faithless Leader -----------------------------------------------------------

/// P1's first main phase with P0's Kai Winn, for which `name` was chosen, and P1's mana.
fn kai(name: &str) -> TestGame {
    let mut t = TestGame::new(2);
    t.answer(P0, DecisionKind::Name, Answer::Text(name.into()));
    t.enter(P0, "Kai Winn, Faithless Leader");
    t.advance_to(P1, Step::PrecombatMain);
    rich(&mut t, P1);
    t
}

#[test]
fn kai_winn_the_name_of_the_spell_as_it_is_cast() {
    cr!("709.3a", "716.3a", "708.4", "707.10");
    let cast = |name: &str, card: &str, method: CastMethod, target: Option<Entity>| {
        let mut t = kai(name);
        let c = t.hand(P1, card);
        let mut s = t.cast(P1, c).method(method);
        if let Some(e) = target {
            s = s.target(e);
        }
        s.go();
        t.resolve_all();
        t.life(P1)
    };
    // The half of a split card, not the other.
    let p0 = Some(P0.into());
    let assault = |name| cast(name, "Assault // Battery", CastMethod::Half(0), p0);
    assert_eq!((assault("Assault"), assault("Battery")), (17, 20));
    // An Adventure, not the creature.
    let stomp = |name| cast(name, "Bonecrusher Giant", CastMethod::Half(1), p0);
    assert_eq!((stomp("Stomp"), stomp("Bonecrusher Giant")), (17, 20));
    // Face down, it has no name.
    let morph = CastMethod::FaceDown(KeywordKind::Morph);
    assert_eq!(cast("Willbender", "Willbender", morph, None), 20);
    // A copy of a spell isn't cast.
    let mut t = kai("Shock");
    let s = casts(&mut t, P0, "Shock", Some(P0.into()));
    casts(&mut t, P1, "Twincast", Some(s.into()));
    t.answer_targets(P1, &[P0.into()]);
    t.resolve_all();
    assert_eq!((t.life(P0), t.life(P1)), (16, 20));
}

#[test]
fn kai_winn_abilities_of_sources_that_left_and_of_permanents() {
    cr!("602.2", "605.3a", "606.2", "608.2h");
    // Sacrificed as a cost, the source had that name.
    let mut t = kai("Mind Stone");
    let m = t.battlefield(P1, "Mind Stone");
    t.activate(P1, m, 1, &[]).unwrap();
    t.resolve_all();
    assert_eq!((t.life(P1), t.on_battlefield(m)), (17, false));
    // A loyalty ability.
    let mut t = kai("Chandra Nalaar");
    let c = t.battlefield(P1, "Chandra Nalaar");
    t.activate(P1, c, 0, &[P0.into()]).unwrap();
    t.resolve_all();
    assert_eq!(t.life(P1), 17);
    // A mana ability activated to pay for another spell.
    let mut t = kai("Llanowar Elves");
    t.battlefield(P1, "Llanowar Elves");
    for l in t.named_on_battlefield("Forest") {
        t.g.objects[l.0 as usize].tapped = true;
    }
    let bears = t.hand(P1, "Grizzly Bears");
    t.cast(P1, bears).go();
    t.resolve_all();
    assert_eq!((t.life(P1), t.on_battlefield(bears)), (17, true));
    // Your own, and a source with another name.
    let mut t = kai("Mind Stone");
    let mine = t.battlefield(P0, "Mind Stone");
    t.activate(P0, mine, 0, &[]).unwrap();
    let ring = t.battlefield(P1, "Sol Ring");
    t.activate(P1, ring, 0, &[]).unwrap();
    t.resolve_all();
    assert_eq!((t.life(P0), t.life(P1)), (20, 20));
}

#[test]
fn kai_winn_only_the_activated_abilities_of_a_source() {
    cr!("602.1", "603.1", "702.6a");
    ruling!(
        "Kai Winn, Faithless Leader",
        "Static and triggered abilities of sources with the chosen name are unaffected."
    );
    // Equip is one; what the Equipment does then is its static ability.
    let mut t = kai("Bonesplitter");
    let b = t.battlefield(P1, "Bonesplitter");
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.activate(P1, b, 0, &[bears.into()]).unwrap();
    t.resolve_all();
    assert_eq!((t.pt(bears), t.life(P1)), ((4, 2), 17));
    // A triggered ability.
    let mut t = kai("Soul Warden");
    t.battlefield(P1, "Soul Warden");
    t.enter(P1, "Grizzly Bears");
    t.resolve_all();
    assert_eq!(t.life(P1), 21);
}

// --- Sahir, Visitor in Darkness -----------------------------------------------------------

/// The game, Sahir and P0's life and Sahir's counters after `what`.
fn sahir(what: impl FnOnce(&mut TestGame)) -> (i32, u32) {
    let mut t = TestGame::new(2);
    let s = t.battlefield(P0, "Sahir, Visitor in Darkness");
    what(&mut t);
    t.resolve_all();
    (t.life(P0), t.counters(s, P1P1))
}

#[test]
fn sahir_the_damage_of_the_eminence_ability() {
    cr!("120.3a", "603.2c", "903.6");
    release_note!("Sahir, Visitor in Darkness", "d53e9de6");
    // On the battlefield: one source deals 1 damage, and the ability triggers once.
    let mut t = TestGame::new(2);
    let s = t.battlefield(P0, "Sahir, Visitor in Darkness");
    t.advance_to(P1, Step::PrecombatMain);
    t.advance_to(P0, Step::Upkeep);
    t.settle();
    assert_eq!(t.stack_len(), 1);
    t.g.resolve_top();
    t.settle();
    assert_eq!((t.life(P0), t.stack_len()), (19, 1));
    t.resolve_all();
    assert_eq!((t.counters(s, P1P1), t.hand_size(P0)), (1, 0));
    // In the command zone it deals the damage, and its other ability doesn't work.
    let mut t = TestGame::with_config(2, GameConfig::commander_game());
    let s = t.command(P0, "Sahir, Visitor in Darkness");
    t.advance_to(P1, Step::PrecombatMain);
    t.advance_to(P0, Step::Upkeep);
    let life = t.life(P0);
    t.settle();
    assert_eq!(t.stack_len(), 1);
    t.resolve_all();
    assert_eq!((t.life(P0), t.counters(s, P1P1)), (life - 1, 0));
}

#[test]
fn sahir_whose_damage_and_whose_life_loss() {
    cr!("119.3", "119.4", "119.5", "120.3b", "702.21a");
    // {T}, Pay 1 life: a mana ability's cost.
    let canopy = |t: &mut TestGame| {
        let l = t.battlefield(P0, "Horizon Canopy");
        t.activate(P0, l, 0, &[]).unwrap();
    };
    assert_eq!(sahir(canopy), (19, 1));
    // Damage that causes no loss of life.
    let infect = |t: &mut TestGame| {
        let text = "Infect\n{T}: ~ deals 1 damage to target player.";
        let c = oracle_card("Test Golem", "Artifact Creature — Golem", text);
        let c = t.custom(P0, c, Zone::Battlefield);
        t.activate(P0, c, 0, &[P0.into()]).unwrap();
    };
    assert_eq!(sahir(infect), (20, 1));
    // Three sources at the same time, Sahir among them.
    let three = |t: &mut TestGame| {
        t.battlefield(P0, "Llanowar Elves");
        t.battlefield(P0, "Llanowar Elves");
        let text = "{T}: Each creature you control deals 1 damage to you.";
        use_artifact(t, P0, text, &[]);
    };
    assert_eq!(sahir(three), (17, 3));
    // Your life total set to 1 less; each player loses 1 life.
    let set = |t: &mut TestGame| use_artifact(t, P0, "{T}: Your life total becomes 19.", &[]);
    assert_eq!(sahir(set), (19, 1));
    let each = |t: &mut TestGame| use_artifact(t, P0, "{T}: Each player loses 1 life.", &[]);
    assert_eq!(sahir(each), (19, 1));
    // An opponent's ability has your creature deal the damage: a source you control.
    let theirs = |t: &mut TestGame| {
        let elves = t.battlefield(P0, "Llanowar Elves");
        let text = "{T}: Target creature deals 1 damage to its controller.";
        use_artifact(t, P1, text, &[elves.into()]);
    };
    assert_eq!(sahir(theirs), (19, 1));
    // An opponent's ability has you pay: "Ward—Pay 1 life."
    let ward = |t: &mut TestGame| {
        let mut bear = oracle_card("Test Bear", "Creature — Bear", "Ward—Pay 1 life.");
        let f = &mut bear.faces[0].chars;
        (f.power, f.toughness) = (Some(2), Some(2));
        let bear = t.custom(P1, bear, Zone::Battlefield);
        casts(t, P0, "Shock", Some(bear.into()));
        t.answer_yes(P0, true);
        t.resolve_all();
        assert!(!t.on_battlefield(bear));
    };
    assert_eq!(sahir(ward), (19, 0));
}

// --- Matoc, Lavamancer ----------------------------------------------------------------------

/// A game with P0's Matoc after `what`, and how many cards its ability exiled.
fn matoc(what: impl FnOnce(&mut TestGame)) -> (TestGame, usize) {
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Matoc, Lavamancer");
    for _ in 0..5 {
        t.library_top(P0, "Plains");
    }
    what(&mut t);
    t.resolve_all();
    let n = find_all(&t, "Plains", Zone::Exile).len();
    (t, n)
}

#[test]
fn matoc_damage_to_one_recipient_at_a_time() {
    cr!("510.4", "614.9", "603.2c", "608.2h");
    // Divided 1 and 1, then both dealt to the same permanent instead.
    let (t, n) = matoc(|t| {
        t.battlefield(P1, "Palisade Giant");
        let bears = t.battlefield(P1, "Grizzly Bears");
        rich(t, P0);
        let c = t.hand(P0, "Electrolyze");
        t.answer(P0, DecisionKind::Divide, Answer::Numbers(vec![1, 1]));
        t.cast(P0, c).targets(&[P1.into(), bears.into()]).go();
    });
    let giant = t.named_on_battlefield("Palisade Giant")[0];
    assert_eq!((t.g.obj(giant).damage, t.life(P1), n), (2, 20, 1));
    // 2 to one and 1 to another, all 3 dealt to it.
    let (t, n) = matoc(|t| {
        t.battlefield(P1, "Palisade Giant");
        let bears = t.battlefield(P1, "Grizzly Bears");
        rich(t, P0);
        let c = t.hand(P0, "Arc Trail");
        t.cast(P0, c).target(P1).target(bears).go();
    });
    let giant = t.named_on_battlefield("Palisade Giant")[0];
    assert_eq!((t.g.obj(giant).damage, t.life(P1), n), (3, 20, 0));
    // Trample: 1 to a blocker and 1 to the player, or 2 and 1.
    for (counters, blocker, exiled) in [(0, "Llanowar Elves", 1), (1, "Grizzly Bears", 0)] {
        let (t, n) = matoc(|t| {
            t.battlefield(P1, "Palisade Giant");
            let b = t.battlefield(P1, blocker);
            let a = t.battlefield(P0, "Grizzly Bears");
            put(t, a, "trample", 1);
            put(t, a, P1P1, counters);
            block(t, P1, &[(b, a)]);
            attack(t, &[(a, P1.into())]);
        });
        let giant = t.named_on_battlefield("Palisade Giant")[0];
        assert_eq!(
            (t.g.obj(giant).damage, t.life(P1), n),
            (2 + counters, 20, exiled)
        );
    }
    // Double strike: 2 and 2 at different times; 1 and 1.
    for (counters, exiled) in [(1, 2), (0, 0)] {
        let (t, n) = matoc(|t| {
            let ace = t.battlefield(P0, "Fencing Ace");
            put(t, ace, P1P1, counters);
            attack(t, &[(ace, P1.into())]);
        });
        assert_eq!((t.life(P1), n), (18 - 2 * counters as i32, exiled));
    }
    // 1, then 1 again by the next instruction.
    let text = "{T}: ~ deals 1 damage to target player. Then ~ deals 1 damage to that player.";
    let (t, n) = matoc(|t| use_artifact(t, P0, text, &[P1.into()]));
    assert_eq!((t.life(P1), n), (18, 0));
    // A source that was sacrificed: a source you controlled; its 1 was doubled.
    let (t, n) = matoc(|t| {
        let fanatic = t.battlefield(P0, "Mogg Fanatic");
        t.battlefield(P0, "Furnace of Rath");
        t.activate(P0, fanatic, 0, &[P1.into()]).unwrap();
    });
    assert_eq!((t.life(P1), n), (18, 1));
}

#[test]
fn matoc_damage_whatever_its_results() {
    cr!("120.3b", "120.3c", "120.3d", "120.3h");
    let shock = |t: &mut TestGame, p: PlayerId, name: &str| {
        let o = t.battlefield(p, name);
        play(t, P0, "Shock", Some(o.into()));
    };
    let (_, n) = matoc(|t| shock(t, P1, "Jace Beleren"));
    assert_eq!(n, 1, "a planeswalker");
    let (_, n) = matoc(|t| shock(t, P0, "Invasion of Zendikar"));
    assert_eq!(n, 1, "a battle");
    let (_, n) = matoc(|t| {
        play(t, P0, "Shock", Some(P0.into()));
    });
    assert_eq!(n, 1, "you");
    // Counters instead of damage marked on a creature, and instead of life lost.
    for (minus, exiled) in [(3, 0), (2, 1)] {
        let (t, n) = matoc(|t| {
            let wurm = t.battlefield(P1, "Craw Wurm");
            let text = format!("Wither\n{{T}}: ~ deals {minus} damage to target creature.");
            use_artifact(t, P0, &text, &[wurm.into()]);
        });
        let wurm = t.named_on_battlefield("Craw Wurm")[0];
        assert_eq!((t.counters(wurm, "-1/-1"), n), (minus, exiled));
    }
    let (t, n) = matoc(|t| {
        let stinger = t.battlefield(P0, "Plague Stinger");
        put(t, stinger, P1P1, 1);
        attack(t, &[(stinger, P1.into())]);
    });
    assert_eq!(
        (t.life(P1), t.g.player(P1).counters.get("poison"), n),
        (20, Some(&2), 1)
    );
}

// --- The Madcap Jester ------------------------------------------------------------------------

/// Whether P0 could cast `card` now.
fn castable(t: &mut TestGame, card: ObjectId) -> bool {
    let was = t.g.clone();
    let c = t.g.current(card);
    let ok = t.cast(P0, c).try_go().is_ok();
    t.g = was;
    ok
}

#[test]
fn the_madcap_jester_cards_searched_for_and_after_it_left() {
    cr!("603.2c", "611.2a", "609.4b", "107.4c");
    // Three cards exiled by one instruction: one trigger, for all of them.
    let mut t = TestGame::new(2);
    let jester = t.battlefield(P0, "The Madcap Jester");
    let cap = t.battlefield(P0, "Jester's Cap");
    let cards = ["Grizzly Bears", "Opt", "Divination"].map(|n| t.library_top(P1, n));
    rich(&mut t, P0);
    t.answer_choose(P0, &cards.map(Entity::from));
    t.activate(P0, cap, 0, &[P1.into()]).unwrap();
    t.g.resolve_top();
    t.settle();
    assert_eq!(t.stack_len(), 1);
    t.resolve_all();
    t.g.move_object(jester, Zone::Exile, MoveCause::Effect, None);
    for c in cards {
        assert_eq!(t.zone(c), Zone::Exile);
        assert!(
            castable(&mut t, c),
            "the permission doesn't need the Jester"
        );
    }
    // One that has left exile before the ability resolves can't be played from where it is.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "The Madcap Jester");
    let c = t.library_top(P1, "Opt");
    let text = "{T}: Each opponent exiles the top card of their library.";
    use_artifact(&mut t, P0, text, &[]);
    t.g.resolve_top();
    t.settle();
    let exiled = t.g.current(c);
    casts(&mut t, P1, "Pull from Eternity", Some(exiled.into()));
    t.resolve_all();
    rich(&mut t, P0);
    assert_eq!(t.zone(c), Zone::Graveyard(P1));
    assert!(!castable(&mut t, c));
    // {C} in a cost can be paid with mana of any type.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "The Madcap Jester");
    t.lands(P0, "Forest", 3);
    let c = t.library_top(P1, "Matter Reshaper");
    let text = "{T}: Each opponent exiles the top card of their library.";
    use_artifact(&mut t, P0, text, &[]);
    t.resolve_all();
    assert!(castable(&mut t, c));
    // Exiled by their own ability: not by yours.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "The Madcap Jester");
    use_artifact(&mut t, P1, "{T}: Exile the top card of your library.", &[]);
    t.resolve();
    assert_eq!(t.stack_len(), 0);
}

/// Permission to play a card that's exiled face down is worth nothing to a player who may not
/// look at it: Grimoire Thief lets its controller look, Doomsday Excruciator no one. (Matt Tabak
/// of Wizards on these cards, Aug 3, 2026: docs/wizards-answers/index.tsv, 3ms6r2mea722o.)
#[test]
fn the_madcap_jester_cards_exiled_face_down() {
    cr!("406.3", "406.3a", "406.3b");
    interp!("face-down-exiled-card-played-only-by-who-may-look");
    for looks in [true, false] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "The Madcap Jester");
        let cards = ["Opt", "Grizzly Bears", "Island"].map(|n| t.library_top(P1, n));
        let thief = t.battlefield(P0, "Grimoire Thief");
        if looks {
            t.answer_targets(P0, &[P1.into()]);
            t.g.tap(thief);
            t.settle();
            t.resolve_all();
        } else {
            t.lands(P0, "Swamp", 6);
            play(&mut t, P0, "Doomsday Excruciator", None);
        }
        rich(&mut t, P0);
        for c in cards.map(|c| t.g.current(c)) {
            assert_eq!((t.zone(c), t.g.obj(c).face_down), (Zone::Exile, true));
            let given = t.g.play_grants.iter().filter(|g| g.object == c).count();
            assert_eq!(given, 1, "the Jester's ability triggered");
        }
        let offered = |t: &mut TestGame| {
            let actions = t.g.legal_actions(P0);
            cards.map(|c| {
                let now = t.g.current(c);
                actions.iter().any(|a| {
                    matches!(a, Action::Cast { card, .. } | Action::PlayLand { card }
                        if *card == now)
                })
            })
        };
        assert_eq!(offered(&mut t), [looks; 3]);
        assert_eq!(castable(&mut t, cards[0]), looks);
        assert_eq!(castable(&mut t, cards[1]), looks);
        // A player who was allowed to look may go on looking, with the Thief gone.
        t.g.move_object(thief, Zone::Exile, MoveCause::Effect, None);
        t.settle();
        assert_eq!(offered(&mut t), [looks; 3]);
        let island = t.g.current(cards[2]);
        assert_eq!(t.play_land(P0, island).is_ok(), looks);
        assert_eq!(t.on_battlefield(island), looks);
    }
}

// --- La Forge, First Contact, The Weaver King, H.M.S. Bounty ----------------------------------

#[test]
fn la_forge_counters_of_the_rules_and_of_proliferate() {
    cr!("122.6a", "715.3a", "715.3c", "701.34a");
    let faeries = |t: &mut TestGame, l: ObjectId| {
        let before = count_named(t, P0, "Faerie Token");
        t.g.objects[l.0 as usize].tapped = false;
        t.activate(P0, l, 0, &[]).unwrap();
        t.resolve_all();
        count_named(t, P0, "Faerie Token") - before
    };
    // A Saga: the lore counter it entered with, and the one of your next first main phase.
    let mut t = TestGame::new(2);
    let l = t.battlefield(P0, "La Forge, Thoughtful as Ever");
    t.enter(P0, "All Good Things...");
    t.resolve_all();
    assert_eq!(faeries(&mut t, l), 1);
    t.advance_to(P1, Step::PrecombatMain);
    assert_eq!(faeries(&mut t, l), 0);
    t.advance_to(P0, Step::PrecombatMain);
    t.resolve_all();
    assert_eq!(faeries(&mut t, l), 1);
    // One more counter of a kind that was there.
    let mut t = TestGame::new(2);
    let l = t.battlefield(P0, "La Forge, Thoughtful as Ever");
    let two = ["Grizzly Bears", "Hill Giant"].map(|n| t.battlefield(P0, n));
    for c in two {
        put(&mut t, c, P1P1, 1);
    }
    t.advance_to(P1, Step::PrecombatMain);
    assert_eq!(faeries(&mut t, l), 0);
    t.answer_choose(P0, &two.map(Entity::from));
    play(&mut t, P0, "Steady Progress", None);
    assert_eq!(faeries(&mut t, l), 2);
}

#[test]
fn first_contact_taken_by_another_player_and_in_a_restarted_game() {
    cr!("601.2i", "608.2c", "728.1");
    // P1 controls it as it resolves and didn't cast it.
    let mut t = TestGame::new(2);
    let fc = casts(&mut t, P0, "First Contact", None);
    casts(&mut t, P1, "Commandeer", Some(fc.into()));
    t.resolve_all();
    assert_eq!((t.life(P0), t.life(P1)), (20, 20));
    // A spell cast in the game that ended isn't one cast in this game.
    let mut t = TestGame::new(2);
    play(&mut t, P0, "Shock", Some(P1.into()));
    let karn = t.battlefield(P0, "Karn Liberated");
    put(&mut t, karn, "loyalty", 14);
    for p in [P0, P1] {
        for _ in 0..20 {
            t.library_top(p, "Forest");
        }
    }
    t.activate(P0, karn, 2, &[]).unwrap();
    t.resolve_all();
    assert!(!t.on_battlefield(karn));
    let life = t.life(P0);
    play(&mut t, P0, "First Contact", None);
    assert_eq!(t.life(P0), life + 2);
}

#[test]
fn all_good_things_what_the_cards_are_in_exile() {
    cr!("709.4", "716.4", "712.6a", "608.2h");
    ruling!(
        "All Good Things...",
        "check whatever cards are exiled with this Saga"
    );
    let gains = |cards: [&str; 3]| {
        let mut t = TestGame::new(2);
        let saga = t.enter(P0, "All Good Things...");
        for (i, name) in cards.iter().enumerate() {
            if i > 0 {
                t.advance_to(P1, Step::Upkeep);
                t.advance_to(P0, Step::PrecombatMain);
            }
            let c = t.hand(P0, name);
            t.answer_choose(P0, &[c.into()]);
            t.resolve_all();
            t.clear_answers();
            assert_eq!(t.zone(c), Zone::Exile);
        }
        t.advance_to(P1, Step::Upkeep);
        t.advance_to(P0, Step::PrecombatMain);
        t.settle();
        assert_eq!((t.counters(saga, "lore"), t.stack_len()), (4, 1));
        // The Saga has left before its last chapter resolves.
        t.g.move_object(saga, Zone::Exile, MoveCause::Effect, None);
        let life = t.life(P0);
        t.resolve_all();
        t.life(P0) - life
    };
    // Both halves of a split card: an instant and a sorcery.
    let commit = "Commit // Memory";
    assert_eq!(gains([commit, "Shock", "Opt"]), 10);
    assert_eq!(gains([commit, "Divination", "Duress"]), 10);
    assert_eq!(gains([commit, "Shock", "Duress"]), 0);
    // Only the creature of an adventurer card, only the front of a double-faced card.
    assert_eq!(gains(["Bonecrusher Giant", "Shock", "Opt"]), 0);
    assert_eq!(
        gains(["Bonecrusher Giant", "Hill Giant", "Ornithopter"]),
        10
    );
    let valki = "Valki, God of Lies // Tibalt, Cosmic Impostor";
    assert_eq!(gains([valki, "Jace Beleren", "Karn Liberated"]), 0);
}

#[test]
fn the_weaver_king_cards_exiled_instead_and_put_there_by_other_means() {
    cr!("614.6", "400.7", "608.2d");
    // Exiled instead of milled, with two opponents who have no such card at all.
    let mut t = TestGame::new(4);
    let king = t.battlefield(P0, "The Weaver King");
    t.battlefield(P0, "Rest in Peace");
    let bears = t.library_top(P1, "Grizzly Bears");
    attack(&mut t, &[(king, P1.into())]);
    assert_eq!((t.life(P1), t.zone(bears)), (17, Zone::Exile));
    // Surveilled by its owner this turn: put there from their library.
    let mut t = TestGame::new(3);
    let king = t.battlefield(P0, "The Weaver King");
    let giant = t.library_top(P2, "Hill Giant");
    let into_graveyard = Answer::Split(vec![], vec![giant]);
    t.answer(P2, DecisionKind::Surveil, into_graveyard);
    play(&mut t, P2, "Consider", None);
    assert_eq!(t.zone(giant), Zone::Graveyard(P2));
    attack(&mut t, &[(king, P1.into())]);
    assert!(t.on_battlefield(giant));
    assert_eq!(t.obj_now(giant).controller, P0);
}
