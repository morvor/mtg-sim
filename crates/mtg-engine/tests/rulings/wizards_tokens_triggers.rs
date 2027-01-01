//! Tokens, and what makes an ability trigger: what Wizards' rules team answered on Bluesky
//! (`docs/wizards-answers/index.tsv`).

use crate::r_p108_common::{obj, put_counters, tokens_with};
use crate::r_s01_common::{attack_with, custom_card, supported, tokens, with_subtype};
use crate::r_s02_common::{create_token, destroy};
use crate::r_s06_common::{activate_containing, attach_new};
use crate::r_s17_common::token_copy;
use crate::r_s25_common::cast_new;
use crate::wizards_common::*;
use mtg_engine::ability::Effect;
use mtg_engine::eval::Ctx;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3k5iumn6gnc27 (Matt Tabak, Aug 21, 2023):
/// Solitary Sanctuary's "you tap" means that you do it, not a player your ability lets tap a
/// creature, a rule of the game (regeneration), or the attacking player.
#[test]
fn solitary_sanctuary_triggers_only_if_you_tap_the_creature() {
    cr!("603.2", "701.19a", "508.1f");
    ruling!(
        "Solitary Sanctuary",
        "It won't trigger if a spell or ability you control instructs an opponent to tap a creature they control."
    );
    for name in [
        "Solitary Sanctuary",
        "Reservoir Kraken",
        "Aggravate",
        "Drudge Skeletons",
    ] {
        supported(name);
    }
    let start = || {
        let mut t = game_of(2);
        t.battlefield(P0, "Solitary Sanctuary");
        let bears = t.battlefield(P0, "Grizzly Bears");
        (t, bears)
    };
    // P0 taps it.
    let (mut t, bears) = start();
    let giant = t.battlefield(P1, "Hill Giant");
    cast_new(&mut t, P0, "Frost Breath", &[obj(giant)]);
    t.answer_targets(P0, &[obj(bears)]);
    t.resolve_all();
    assert!(t.obj_now(giant).tapped);
    assert_eq!(t.counters(bears, "+1/+1"), 1);

    // Reservoir Kraken has P1 tap it.
    let (mut t, bears) = start();
    let giant = t.battlefield(P1, "Hill Giant");
    let kraken = t.battlefield(P0, "Reservoir Kraken");
    t.answer_yes(P1, true);
    t.answer_choose(P1, &[obj(giant)]);
    t.advance_to(P0, Step::BeginningOfCombat);
    t.resolve_all();
    assert!(t.obj_now(giant).tapped && t.obj_now(kraken).tapped);
    assert_eq!(tokens_with(&t, P0, "Fish"), 1);
    assert_eq!(t.counters(bears, "+1/+1"), 0);
    assert_eq!(t.counters(kraken, "+1/+1"), 0);

    // It regenerates because of P0's spell.
    let (mut t, bears) = start();
    let skeletons = t.battlefield(P1, "Drudge Skeletons");
    t.lands(P1, "Swamp", 1);
    t.activate(P1, skeletons, 0, &[]).unwrap();
    t.resolve_all();
    cast_new(&mut t, P0, "Murder", &[obj(skeletons)]);
    t.resolve_all();
    assert!(t.on_battlefield(skeletons) && t.obj_now(skeletons).tapped);
    assert_eq!(t.counters(bears, "+1/+1"), 0);

    // It attacks because P0's spell makes it.
    let (mut t, bears) = start();
    let giant = t.battlefield(P1, "Hill Giant");
    t.set_step(P1, Step::PrecombatMain);
    cast_new(&mut t, P0, "Aggravate", &[pl(P1)]);
    t.resolve_all();
    attack_with(&mut t, &[]);
    assert!(t.g.is_attacking(giant) && t.obj_now(giant).tapped);
    assert_eq!(t.stack_len(), 0);
    assert_eq!(t.counters(bears, "+1/+1"), 0);
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lahg4nwjhs2m (Matt Tabak, Nov 8, 2024): if
/// creating two Faeries is no longer in the modified event, "when you do" doesn't trigger.
#[test]
fn faebloom_tricks_reflexive_ability_doesnt_trigger_for_other_tokens() {
    cr!("603.12", "614.6");
    interp!("reflexive-trigger-per-specified-token");
    supported("Faebloom Trick");
    supported("Divine Visitation");
    let mut t = game_of(2);
    t.battlefield(P0, "Divine Visitation");
    let bears = t.battlefield(P1, "Grizzly Bears");
    cast_new(&mut t, P0, "Faebloom Trick", &[]);
    t.resolve();
    assert_eq!(tokens_with(&t, P0, "Angel"), 2);
    assert_eq!(tokens_with(&t, P0, "Faerie"), 0);
    assert_eq!(t.stack_len(), 0);
    assert!(!t.obj_now(bears).tapped);
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lbiabzfvqs2g (Matt Tabak, Nov 21, 2024): the
/// opponent who creates Dowsing Dagger's Plants owns them.
#[test]
fn the_player_who_creates_a_token_owns_it() {
    cr!("111.2");
    supported("Dowsing Dagger");
    let mut t = game_of(3);
    t.answer_targets(P0, &[pl(P2)]);
    t.enter(P0, "Dowsing Dagger");
    t.resolve_all();
    let plants = with_subtype(&t, P2, "Plant");
    assert_eq!(plants.len(), 2);
    for p in plants {
        let o = t.g.obj(p);
        assert!(o.is_token() && o.owner == P2 && o.controller == P2);
    }
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lbik73zmjc2g (Matt Tabak, Nov 21, 2024): the
/// copy effect ends as the end step begins, before abilities that trigger then are looked at.
#[test]
fn nikos_shards_have_no_end_step_trigger_of_the_creature_they_copied() {
    cr!("500.4", "500.6", "603.2b");
    supported("Priest of the Blessed Graf");
    for niko_acts in [false, true] {
        let mut t = game_of(2);
        // "At the beginning of your end step, create X 1/1 white Spirit creature tokens with
        // flying, where X is the number of opponents who control more lands than you."
        t.lands(P1, "Swamp", 1);
        let niko = t.enter(P0, "Niko, Light of Hope");
        t.resolve_all();
        let shards = tokens(&t, P0);
        assert_eq!(shards.len(), 2);
        ready(&mut t, niko);
        let priest = t.battlefield(P0, "Priest of the Blessed Graf");
        if niko_acts {
            rich(&mut t, P0);
            t.activate(P0, niko, 0, &[obj(priest)]).unwrap();
            t.resolve_all();
            for s in &shards {
                assert_eq!(t.obj_now(*s).chars.name, "Priest of the Blessed Graf");
            }
        }
        t.advance_to(P0, Step::End);
        t.settle();
        assert_eq!(t.stack_len(), 1, "Niko's return or the Priest's ability");
        t.resolve_all();
        assert_eq!(
            t.named_on_battlefield("Priest of the Blessed Graf").len(),
            1
        );
        assert_eq!(tokens_with(&t, P0, "Spirit"), usize::from(!niko_acts));
    }
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3leffwp2cyk2a (Matt Tabak, Dec 28, 2024): what
/// happened "this turn" is still true during the cleanup step, after "this turn" effects ended.
#[test]
fn goddric_is_a_dragon_until_the_turn_is_over() {
    cr!("514.2", "514.3a", "611.3a");
    supported("Goddric, Cloaked Reveler");
    let mut t = game_of(2);
    // P1's Megrim ("Whenever an opponent discards a card, this enchantment deals 2 damage to
    // that player.") triggers for the discard of the cleanup step, so players get priority.
    t.battlefield(P1, "Megrim");
    let goddric = t.battlefield(P0, "Goddric, Cloaked Reveler");
    assert!(!is_a(&mut t, goddric, "Dragon"));
    t.enter(P0, "Grizzly Bears");
    t.enter(P0, "Hill Giant");
    t.resolve_all();
    assert_eq!(t.pt(goddric), (4, 4));
    // Its ability gives "until end of turn" +1/+0.
    rich(&mut t, P0);
    activate_containing(&mut t, P0, goddric, "Dragons you control").unwrap();
    t.resolve_all();
    assert_eq!(t.pt(goddric), (5, 4));
    for _ in 0..8 {
        t.hand(P0, "Island");
    }
    t.advance_to(P0, Step::Cleanup);
    assert_eq!((t.stack_len(), t.hand_size(P0)), (1, 7), "Megrim's trigger");
    assert_eq!(t.pt(goddric), (4, 4), "the +1/+0 ended");
    assert!(is_a(&mut t, goddric, "Dragon"));
    t.resolve_all();
    assert_eq!(t.pt(goddric), (4, 4));
    t.advance_to(P1, Step::Upkeep);
    assert_eq!(t.pt(goddric), (3, 3));
    assert!(!is_a(&mut t, goddric, "Dragon") && is_a(&mut t, goddric, "Noble"));
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lfgogacshs2b (Matt Tabak, Jan 11, 2025): a
/// Bear token isn't a Fish token though it will be every creature type on the battlefield; a token
/// created with changeling is.
#[test]
fn fishers_talent_replaces_a_changeling_token_but_not_a_bear_under_maskwood_nexus() {
    cr!("614.1a", "111.3", "702.73a");
    for name in ["Fisher's Talent", "Maskwood Nexus", "Bearscape"] {
        supported(name);
    }
    let mut t = game_of(2);
    let talent = t.battlefield(P0, "Fisher's Talent");
    for level in [2, 3] {
        t.g.exec(
            &Effect::SetClassLevel { level },
            &mut Ctx::new(Some(talent), P0),
        );
    }
    let nexus = t.battlefield(P0, "Maskwood Nexus");
    let bearscape = t.battlefield(P0, "Bearscape");
    t.graveyard(P0, "Island");
    t.graveyard(P0, "Island");
    rich(&mut t, P0);
    t.activate(P0, bearscape, 0, &[]).unwrap();
    t.resolve_all();
    let made = tokens(&t, P0);
    assert_eq!(made.len(), 1);
    assert_eq!(t.pt(made[0]), (2, 2));
    assert_eq!(t.obj(made[0]).chars.colors, ColorSet::single(Color::Green));
    assert!(is_a(&mut t, made[0], "Fish") && is_a(&mut t, made[0], "Shark"));
    t.activate(P0, nexus, 0, &[]).unwrap();
    t.resolve_all();
    let new: Vec<ObjectId> = tokens(&t, P0)
        .into_iter()
        .filter(|o| *o != made[0])
        .collect();
    assert_eq!(new.len(), 1);
    assert_eq!(t.pt(new[0]), (8, 8));
    assert_eq!(t.obj(new[0]).chars.colors, ColorSet::single(Color::Blue));
}

/// So is a token created as a copy of Firdoch Core, a kindred artifact with changeling: kindreds
/// have creature types too.
#[test]
fn a_kindred_token_created_with_changeling_is_a_fish_token() {
    cr!("614.1a", "702.73a", "205.3m");
    supported("Firdoch Core");
    supported("Molten Duplication");
    let mut t = game_of(2);
    let talent = t.battlefield(P0, "Fisher's Talent");
    t.g.exec(
        &Effect::SetClassLevel { level: 2 },
        &mut Ctx::new(Some(talent), P0),
    );
    let core = t.battlefield(P0, "Firdoch Core");
    cast_new(&mut t, P0, "Molten Duplication", &[obj(core)]);
    t.resolve_all();
    let made = tokens(&t, P0);
    assert_eq!(made.len(), 1);
    // "If you would create a Fish token, create a 3/3 blue Shark creature token instead."
    assert_eq!(t.pt(made[0]), (3, 3));
    assert!(is_a(&mut t, made[0], "Shark") && !is_a(&mut t, made[0], "Shapeshifter"));
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lg7b3rcgac2g (Matt Tabak, Jan 20, 2025): one
/// counter was moved, so you gain 1 life, though Hardened Scales puts two on the creature.
#[test]
fn black_panther_counts_the_counters_moved_not_those_put() {
    cr!("122.5", "614.1a");
    supported("Black Panther, Wakandan King");
    let mut t = game_of(2);
    islands_on_top(&mut t, P0, 3);
    t.battlefield(P0, "Hardened Scales");
    let panther = t.battlefield(P0, "Black Panther, Wakandan King");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let land = t.battlefield(P0, "Forest");
    put_counters(&mut t, land, "+1/+1", 1);
    assert_eq!(t.counters(land, "+1/+1"), 1);
    rich(&mut t, P0);
    t.activate(P0, panther, 0, &[obj(land), obj(bears)])
        .unwrap();
    t.resolve_all();
    assert_eq!(t.counters(land, "+1/+1"), 0);
    assert_eq!(t.counters(bears, "+1/+1"), 2);
    assert_eq!((t.life(P0), drawn(&t, P0)), (21, 1));
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lggjldgwqs2l (Matt Tabak, Jan 23, 2025):
/// Ketramose's ability looks back in time, so it sees Ketramose itself exiled; a token isn't a card.
#[test]
fn ketramose_sees_itself_exiled_unless_its_a_token() {
    cr!("603.10a", "111.6");
    supported("Ketramose, the New Dawn");
    for token in [false, true] {
        let mut t = game_of(2);
        islands_on_top(&mut t, P0, 3);
        let ketramose = if token {
            let original = t.battlefield(P1, "Ketramose, the New Dawn");
            token_copy(&mut t, P0, original)[0]
        } else {
            t.battlefield(P0, "Ketramose, the New Dawn")
        };
        // Its controller gains 4 life.
        cast_new(&mut t, P1, "Swords to Plowshares", &[obj(ketramose)]);
        t.resolve_all();
        assert!(!t.on_battlefield(ketramose));
        let (draws, life) = if token { (0, 24) } else { (1, 23) };
        assert_eq!((drawn(&t, P0), t.life(P0)), (draws, life), "token {token}");
    }
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3liabnzctmc22 (Matt Tabak, Feb 15, 2025):
/// "Also looks like no to me." The ability that triggers when the enchanted creature dies can find
/// the Aura in its owner's graveyard, not in exile.
#[test]
fn ghoulish_impetus_exiled_by_a_finality_counter_doesnt_return() {
    cr!("400.7f", "122.1h", "704.5m");
    supported("Ghoulish Impetus");
    for finality in [false, true] {
        let mut t = game_of(2);
        let bears = t.battlefield(P1, "Grizzly Bears");
        t.battlefield(P1, "Hill Giant");
        let aura = attach_new(&mut t, P0, "Ghoulish Impetus", bears);
        if finality {
            put_counters(&mut t, aura, "finality", 1);
        }
        destroy(&mut t, bears);
        t.resolve_all();
        assert_eq!(t.in_exile("Ghoulish Impetus"), finality);
        assert_eq!(t.in_graveyard(P0, "Ghoulish Impetus"), !finality);
        t.advance_to(P0, Step::End);
        t.resolve_all();
        let back = t.named_on_battlefield("Ghoulish Impetus").len();
        assert_eq!(back, usize::from(!finality));
        assert_eq!(t.in_exile("Ghoulish Impetus"), finality);
    }
}

/// P0 casts Tempt with Bunnies with `card` on the battlefield; of the three opponents the first
/// `accept` do. How often P0's `card` triggered.
fn tempt(card: &str, accept: usize) -> (TestGame, usize) {
    supported("Tempt with Bunnies");
    supported(card);
    let mut t = game_of(4);
    for p in [P0, P1, P2, P3] {
        islands_on_top(&mut t, p, 12);
    }
    t.battlefield(P0, card);
    for (i, p) in [P1, P2, P3].into_iter().enumerate() {
        t.answer_yes(p, i < accept);
    }
    cast_new(&mut t, P0, "Tempt with Bunnies", &[]);
    t.resolve();
    t.settle();
    assert_eq!(with_subtype(&t, P0, "Rabbit").len(), 1 + accept);
    let n = t.stack_len();
    (t, n)
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3likcn5ciis2a (Matt Tabak, Feb 19, 2025) and
/// https://bsky.app/profile/wotcmatt.bsky.social/post/3limcwq7syc2f (Feb 20, 2025): your first
/// Rabbit, then all the others at once. (Jess Dunks said otherwise on Aug 2, 2026,
/// https://bsky.app/profile/wotcjess.bsky.social/post/3ms4ptrpyuc2d: once for each opponent who
/// accepted.)
#[test]
fn marneus_calgar_triggers_twice_for_tempt_with_bunnies() {
    cr!("608.2f", "603.2c");
    interp!("for-each-tokens-counters-life-one-event");
    for (accept, triggers) in [(0, 1), (1, 2), (2, 2), (3, 2)] {
        let (mut t, n) = tempt("Marneus Calgar", accept);
        assert_eq!(n, triggers, "{accept} accepted");
        assert_eq!(drawn(&t, P0), 1 + accept);
        t.resolve_all();
        assert_eq!(drawn(&t, P0), 1 + accept + triggers);
    }
}

/// The three opponents' Rabbits enter at the same time, so Kambal ("Whenever one or more tokens
/// your opponents control enter, for each of them, create a tapped token that's a copy of it. This
/// ability triggers only once each turn.") copies all three. (Jess Dunks, Aug 2, 2026,
/// https://bsky.app/profile/wotcjess.bsky.social/post/3ms4skozol22d: only one, against the ruling.)
#[test]
fn kambal_copies_the_rabbit_of_each_opponent_who_accepted() {
    cr!("608.2f", "603.2c");
    ruling!(
        "Tempt with Bunnies",
        "After each opponent has decided, the effect happens simultaneously for each one who accepted the offer."
    );
    let (mut t, _) = tempt("Kambal, Profiteering Mayor", 3);
    t.resolve_all();
    let rabbits = with_subtype(&t, P0, "Rabbit");
    let tapped = rabbits.iter().filter(|r| t.obj(**r).tapped).count();
    assert_eq!((rabbits.len(), tapped), (7, 3));
}

/// The same if each of them creates two tokens of different kinds: all four are created together.
#[test]
fn two_kinds_of_tokens_of_each_opponent_who_accepted_are_created_together() {
    cr!("608.2e", "608.2f", "603.2c");
    let offer = custom_card(
        "Tempting Zoo",
        "Sorcery",
        "{G}",
        None,
        "Each opponent may draw a card and create a 1/1 white Rabbit creature token and a 2/2 green \
         Bear creature token. For each opponent who does, you gain 1 life.",
    );
    let mut t = game_of(3);
    for p in [P1, P2] {
        islands_on_top(&mut t, p, 2);
        t.answer_yes(p, true);
    }
    t.battlefield(P0, "Kambal, Profiteering Mayor");
    let card = t.custom(P0, offer, Zone::Hand(P0));
    rich(&mut t, P0);
    t.cast(P0, card).go();
    t.resolve_all();
    let of = |t: &TestGame, p| ["Rabbit", "Bear"].map(|ty| with_subtype(t, p, ty).len());
    assert_eq!([of(&t, P1), of(&t, P2)], [[1, 1], [1, 1]]);
    assert_eq!(of(&t, P0), [2, 2], "Kambal's copies");
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lj3yom3s6s26 (Matt Tabak, Feb 26, 2025): an
/// ability that triggers when a land is tapped for mana doesn't if no mana was produced.
#[test]
fn trace_of_abundance_doesnt_trigger_if_gond_gate_makes_no_mana() {
    cr!("106.12a", "106.7", "605.1b");
    supported("Gond Gate");
    supported("Trace of Abundance");
    for other_gate in [false, true] {
        let mut t = game_of(2);
        let gate = t.battlefield(P0, "Gond Gate");
        attach_new(&mut t, P0, "Trace of Abundance", gate);
        if other_gate {
            t.battlefield(P0, "Black Dragon Gate");
        }
        // "{T}: Add one mana of any color that a Gate you control could produce."
        activate_containing(&mut t, P0, gate, "a Gate you control").unwrap();
        t.resolve_all();
        assert!(t.obj(gate).tapped);
        assert_eq!(mana(&t, P0), if other_gate { 2 } else { 0 });
    }
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lpkgntxfzs2b (Matt Tabak, May 19, 2025):
/// Zidane sees a temporary control effect run out.
#[test]
fn zidane_makes_a_treasure_as_the_opponent_gets_the_creature_back() {
    cr!("603.2", "514.2", "514.3a");
    supported("Zidane, Tantalus Thief");
    let mut t = game_of(2);
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.answer_targets(P0, &[obj(bears)]);
    t.enter(P0, "Zidane, Tantalus Thief");
    t.resolve_all();
    assert_eq!(t.obj_now(bears).controller, P0);
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert_eq!(tokens(&t, P0).len(), 0);
    t.advance_to(P1, Step::Upkeep);
    t.resolve_all();
    assert_eq!(t.obj_now(bears).controller, P1);
    assert_eq!(tokens_with(&t, P0, "Treasure"), 1);
    assert_eq!(tokens(&t, P1).len(), 0);
}
