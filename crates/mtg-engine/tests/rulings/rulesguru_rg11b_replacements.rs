//! Situations of RulesGuru's questions (docs/rulesguru/README.md, batch rg-11), in our own
//! words: replacement and prevention effects, the order they're applied in, and what enters
//! (CR 614–616).

use crate::r_p103_common::prefer_replacement;
use crate::r_residue_counters_common::{dealt_to, marked};
use crate::r_s01_common::{stack_library, tokens, with_subtype};
use crate::r_s06_common::{activate_containing, attach_new};
use crate::r_s24_common::{controller, tapped};
use crate::r_s35_common::load_dice;
use crate::rulesguru_common::*;
use crate::rulesguru_rg07_common::*;
use crate::rulesguru_rg08_common::*;
use crate::rulesguru_rg11a_common::all_tokens;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;
use std::collections::BTreeSet;

fn o(id: ObjectId) -> Entity {
    Entity::Object(id)
}

/// Who controls and who owns each token of the kind `kind`, P0's first.
fn held(t: &TestGame, kind: &str) -> Vec<(PlayerId, PlayerId)> {
    let all = all_tokens(t).into_iter();
    let mut v: Vec<_> = all
        .filter(|(name, ..)| name.starts_with(kind))
        .map(|(_, controller, owner)| (controller, owner))
        .collect();
    v.sort();
    v
}

/// How many times `p` was asked which replacement or prevention effect to apply.
fn orders(t: &TestGame, p: PlayerId) -> usize {
    asked_of(t, p, 0, |d| matches!(d, Decision::ChooseReplacement { .. }))
}

#[test]
fn crafty_cutpurse_doesnt_take_back_a_token_taken_by_gather_specimens() {
    cr!("111.2", "616.1f", "616.1g");
    interp!("crafty-cutpurse-doesnt-return-a-token-gather-specimens-takes");
    rulesguru!(526);
    // Sprout's token is created under P0's control, so P0's Cutpurse, whose effect is on
    // tokens created under an opponent's control, has nothing to change; Gather Specimens
    // then changes only under whose control it enters. (RulesGuru has Cutpurse's effect
    // become applicable by that.)
    for cutpurse in [true, false] {
        let mut t = game(&[
            "Sprout",
            "Gather Specimens",
            "Crafty Cutpurse",
            "Secrets of the Key",
        ]);
        let sprout = t.hand(P0, "Sprout");
        cast_for(&mut t, P0, sprout, "G", &[]);
        let specimens = t.hand(P1, "Gather Specimens");
        cast_for(&mut t, P1, specimens, "UUUCCC", &[]);
        if cutpurse {
            let c = t.hand(P0, "Crafty Cutpurse");
            cast_for(&mut t, P0, c, "UCCC", &[]);
        }
        t.resolve_all();
        assert_eq!(held(&t, "Saproling"), [(P1, P0)], "{cutpurse}");
        // P1's own is created under P0's control if Cutpurse's effect is there, and taken
        // all the same as it enters.
        cast_out(&mut t, P1, "Sprout", "G", &[]);
        assert_eq!(held(&t, "Saproling"), [(P1, P0), (P1, P1)], "{cutpurse}");
        // A Clue is no creature: P0 keeps it.
        cast_out(&mut t, P1, "Secrets of the Key", "U", &[]);
        let holder = if cutpurse { P0 } else { P1 };
        assert_eq!(held(&t, "Clue"), [(holder, P1)], "{cutpurse}");
    }
}

#[test]
fn effects_on_whose_control_a_token_is_created_under_come_before_those_on_whose_it_enters_under() {
    cr!("111.2", "616.1b", "616.1f", "616.1g", "614.5");
    interp!("who-creates-a-token-that-enters-under-another-players-control");
    interp!("crafty-cutpurse-doesnt-return-a-token-gather-specimens-takes");
    ruling!(
        "Crafty Cutpurse",
        "Crafty Cutpurse’s replacement effect is applied before any other replacement effects that would also modify how the token enters the battlefield."
    );
    rulesguru!(526);
    // P0 creates a token in each case; both players' effects are there before.
    for (cutpurses, specimens, whose) in [
        // Created under P1's control, it enters under P0's.
        (vec![P1], vec![P0], P0),
        // The same, and P1's Specimens takes it again.
        (vec![P1], vec![P0, P1], P1),
        // P1's Cutpurse, then P0's: created under P0's control, it enters under P1's.
        (vec![P0, P1], vec![P1], P1),
        // P0's Cutpurse has nothing to change, before P1's Specimens or after it; P0's
        // Specimens does.
        (vec![P0], vec![P0, P1], P0),
    ] {
        let mut t = game(&["Sprout", "Gather Specimens", "Crafty Cutpurse"]);
        for p in &cutpurses {
            t.enter(*p, "Crafty Cutpurse");
            t.resolve_all();
        }
        for p in &specimens {
            respond(&mut t, *p, "Gather Specimens", "UUUCCC", &[]);
        }
        cast_out(&mut t, P0, "Sprout", "G", &[]);
        let got = held(&t, "Saproling");
        assert_eq!(got, [(whose, P0)], "{cutpurses:?} {specimens:?}");
        // One effect at a time was applicable.
        let asked = [P0, P1].map(|p| orders(&t, p));
        assert_eq!(asked, [0, 0], "{cutpurses:?} {specimens:?}");
    }
    // Tokens of several kinds, created by one instruction: copies of all three creatures.
    let mut t = game(&["Clone Legion", "Gather Specimens", "Crafty Cutpurse"]);
    t.battlefield(P0, "Gray Ogre");
    t.battlefield(P0, "Craw Wurm");
    t.enter(P0, "Crafty Cutpurse");
    t.resolve_all();
    respond(&mut t, P1, "Gather Specimens", "UUUCCC", &[]);
    let legion = t.hand(P0, "Clone Legion");
    cast_for(&mut t, P0, legion, "UUCCCCCCC", &[Entity::Player(P0)]);
    t.resolve_all();
    assert_eq!(held(&t, ""), [(P1, P0); 3]);
}

#[test]
fn crafty_cutpurse_doesnt_take_back_a_copy_of_xantcha() {
    cr!("111.2", "616.1g", "614.12");
    interp!("crafty-cutpurse-doesnt-return-a-token-gather-specimens-takes");
    ruling!(
        "Xantcha, Sleeper Agent",
        "the player who creates the token is its owner, not the player under whose control it enters the battlefield."
    );
    // Her own effect has the copy enter under an opponent's control; it's still created
    // under P0's.
    let mut t = game(&[
        "Xantcha, Sleeper Agent",
        "Cackling Counterpart",
        "Crafty Cutpurse",
    ]);
    let xantcha = t.battlefield(P0, "Xantcha, Sleeper Agent");
    t.enter(P0, "Crafty Cutpurse");
    t.resolve_all();
    let counterpart = t.hand(P0, "Cackling Counterpart");
    cast_for(&mut t, P0, counterpart, "UUC", &[o(xantcha)]);
    t.resolve_all();
    let copy = ("Xantcha, Sleeper Agent".to_string(), P1, P0);
    assert_eq!(all_tokens(&t), [copy]);
}

#[test]
fn two_tokens_copying_sakashima_can_enter_as_copies_of_different_creatures() {
    cr!("616.1g", "616.2", "614.12a", "707.2");
    ruling!(
        "Rite of Replication",
        "Any \"as [this creature] enters\" or \"[this creature] enters with\" abilities of the creature will also work."
    );
    rulesguru!(527);
    let mut t = game(&[
        "Parallel Lives",
        "Sakashima the Impostor",
        "Rite of Replication",
        "Mirror Gallery",
    ]);
    // (All three are named Sakashima the Impostor: no legend rule.)
    t.battlefield(P0, "Mirror Gallery");
    t.battlefield(P0, "Parallel Lives");
    let sakashima = t.battlefield(P0, "Sakashima the Impostor");
    let ogre = t.battlefield(P1, "Gray Ogre");
    let wurm = t.battlefield(P1, "Craw Wurm");
    let rite = t.hand(P0, "Rite of Replication");
    for c in [ogre, wurm] {
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[o(c)]);
    }
    cast_for(&mut t, P0, rite, "UUCC", &[o(sakashima)]);
    t.resolve();
    let mut pts: Vec<(i32, i32)> = tokens(&t, P0).iter().map(|c| t.pt(*c)).collect();
    pts.sort();
    assert_eq!(pts, [(2, 2), (6, 4)]);
}

#[test]
fn one_creature_devoured_gives_only_one_of_the_two_hellions_counters() {
    cr!("616.1g", "616.2", "702.82a", "614.16");
    ruling!(
        "Caldera Hellion",
        "A creature you already control can be devoured by only one of them, however."
    );
    rulesguru!(528);
    // Doubling Season makes two tokens first, and each devours for itself.
    for both_try in [false, true] {
        let mut t = game(&["Doubling Season", "Caldera Hellion", "Rite of Replication"]);
        t.battlefield(P0, "Doubling Season");
        let hellion = t.battlefield(P0, "Caldera Hellion");
        let ogre = t.battlefield(P0, "Gray Ogre");
        let rite = t.hand(P0, "Rite of Replication");
        t.answer_choose(P0, &[o(ogre)]);
        let second = if both_try { vec![o(ogre)] } else { vec![] };
        t.answer_choose(P0, &second);
        cast_for(&mut t, P0, rite, "UUCC", &[o(hellion)]);
        t.resolve();
        assert!(!t.on_battlefield(ogre));
        let made = tokens(&t, P0);
        let mut n: Vec<u32> = made.iter().map(|c| t.counters(*c, "+1/+1")).collect();
        n.sort();
        assert_eq!(n, [0, 2], "both try: {both_try}");
    }
}

#[test]
fn altered_ego_under_essence_of_the_wild_is_no_copy_of_the_ceratops() {
    cr!("616.1c", "616.1f", "707.9e");
    ruling!(
        "Essence of the Wild",
        "No matter what order these effects are applied, the creature will be a copy of Essence of the Wild when it enters."
    );
    rulesguru!(606);
    for first in [0, 1] {
        let mut t = game(&[
            "Essence of the Wild",
            "Altered Ego",
            "Quakestrider Ceratops",
        ]);
        t.battlefield(P0, "Essence of the Wild");
        let ceratops = t.battlefield(P1, "Quakestrider Ceratops");
        let ego = t.hand(P0, "Altered Ego");
        t.answer(P0, DecisionKind::Replacement, Answer::Index(first));
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[o(ceratops)]);
        add_mana(&mut t, P0, "GUCCCC");
        t.cast(P0, ego).x(2).go();
        t.resolve_all();
        assert_eq!(orders(&t, P0), 1, "{first}");
        assert_eq!(t.obj_now(ego).chars.name, "Essence of the Wild", "{first}");
        assert_eq!(t.pt(ego), (6, 6), "{first}");
        assert_eq!(t.counters(ego, "+1/+1"), 0, "{first}");
    }
}

#[test]
fn hooded_hydra_gets_eleven_or_twelve_counters_under_an_opponents_primal_vigor() {
    cr!("614.1e", "616.1", "616.1f", "708.11");
    ruling!(
        "Primal Vigor",
        "It doesn't matter who controls the tokens or the creature that the +1/+1 counters are being placed on."
    );
    rulesguru!(617);
    for (first, counters) in [("Hardened Scales", 12), ("Primal Vigor", 11)] {
        let mut t = game(&["Hooded Hydra", "Hardened Scales", "Primal Vigor"]);
        t.battlefield(P0, "Hardened Scales");
        t.battlefield(P1, "Primal Vigor");
        let hydra = t.hand(P0, "Hooded Hydra");
        add_mana(&mut t, P0, "CCC");
        t.cast(P0, hydra)
            .method(CastMethod::FaceDown(KeywordKind::Morph))
            .go();
        t.resolve_all();
        let hydra = t.g.current(hydra);
        add_mana(&mut t, P0, "GGCCC");
        prefer_replacement(&mut t, P0, first);
        assert!(crate::r_s11_common::turn_face_up(&mut t, P0, hydra));
        assert_eq!(t.counters(hydra, "+1/+1"), counters, "{first} first");
    }
}

#[test]
fn two_colossi_discarded_at_once_shuffle_the_library_twice() {
    cr!("701.24f", "614.6", "603.2c");
    rulesguru!(652);
    let mut t = game(&["Psychic Surgery", "Mind Rot", "Blightsteel Colossus"]);
    let surgery = t.battlefield(P0, "Psychic Surgery");
    for _ in 0..2 {
        t.hand(P1, "Blightsteel Colossus");
    }
    let library = t.library_size(P1);
    let rot = t.hand(P0, "Mind Rot");
    cast_for(&mut t, P0, rot, "BCC", &[Entity::Player(P1)]);
    t.resolve();
    t.settle();
    assert_eq!(crate::r_p189_common::triggers_of(&t, surgery), 2);
    assert_eq!(t.library_size(P1), library + 2);
    assert_eq!(t.graveyard_size(P1), 0);
}

#[test]
fn xantcha_given_to_an_opponent_is_no_copy_of_essence_of_the_wild() {
    cr!("616.1b", "616.1f", "614.12");
    ruling!(
        "Essence of the Wild",
        "first control-changing effects (such as Gather Specimens), then copy effects (such as the abilities of Essence of the Wild and Clone), then all other effects."
    );
    rulesguru!(722);
    let mut t = game(&["Essence of the Wild", "Xantcha, Sleeper Agent"]);
    t.battlefield(P0, "Essence of the Wild");
    let xantcha = cast_out(&mut t, P0, "Xantcha, Sleeper Agent", "BRC", &[]);
    assert_eq!(controller(&mut t, xantcha), P1);
    assert_eq!(t.obj_now(xantcha).chars.name, "Xantcha, Sleeper Agent");
}

#[test]
fn metallurgeon_regenerated_once_is_destroyed_by_austere_commands_second_mode() {
    cr!("701.19a", "614.8", "608.2c");
    ruling!(
        "Austere Command",
        "Each of the chosen modes happens sequentially."
    );
    rulesguru!(735);
    // Artifacts and creatures with mana value 3 or less; artifacts and enchantments.
    for (modes, survives) in [([0, 2], false), ([0, 1], true)] {
        let mut t = game(&["Metallurgeon", "Austere Command"]);
        let metallurgeon = t.battlefield(P1, "Metallurgeon");
        let command = t.hand(P0, "Austere Command");
        add_mana(&mut t, P0, "WWCCCC");
        t.cast(P0, command).modes(&modes).go();
        add_mana(&mut t, P1, "W");
        activate_containing_at(&mut t, P1, metallurgeon, "Regenerate", &[o(metallurgeon)]).unwrap();
        t.resolve_all();
        assert_eq!(t.on_battlefield(metallurgeon), survives, "{modes:?}");
    }
}

#[test]
fn dralnus_controller_sacrifices_three_or_six_permanents_under_furnace_of_rath() {
    cr!("616.1", "616.1f", "614.6");
    ruling!(
        "Dralnu, Lich Lord",
        "Dralnu may be one of the permanents you sacrifice while applying its replacement effect."
    );
    rulesguru!(749);
    for (first, others) in [("Dralnu", 2), ("Furnace of Rath", 5)] {
        let mut t = game(&["Dralnu, Lich Lord", "Furnace of Rath", "Urza's Rage"]);
        let dralnu = t.battlefield(P1, "Dralnu, Lich Lord");
        let furnace = t.battlefield(P1, "Furnace of Rath");
        let swamps = t.lands(P1, "Swamp", 6);
        prefer_replacement(&mut t, P1, first);
        let chosen: Vec<Entity> = [furnace]
            .iter()
            .chain(&swamps[..others])
            .map(|c| o(*c))
            .collect();
        t.answer_choose(P1, &chosen);
        let rage = t.hand(P0, "Urza's Rage");
        cast_for(&mut t, P0, rage, "RCC", &[o(dralnu)]);
        t.resolve_all();
        assert!(!t.on_battlefield(furnace), "{first}");
        let left = t.named_on_battlefield("Swamp").len();
        assert_eq!(left, 6 - others, "{first}");
        assert!(t.on_battlefield(dralnu), "{first}");
        assert_eq!(marked(&t, dralnu), 0, "{first}");
    }
}

#[test]
fn umbra_armor_doesnt_save_a_sacrificed_creature() {
    cr!("702.89a", "701.21a", "701.8b");
    ruling!(
        "Snake Umbra",
        "Umbra armor has no effect if the enchanted creature is put into a graveyard for any other reason, such as if it's sacrificed"
    );
    rulesguru!(894);
    let mut t = game(&["Nyxborn Colossus", "Snake Umbra", "Consuming Vapors"]);
    let colossus = t.battlefield(P1, "Nyxborn Colossus");
    let umbra = attach_new(&mut t, P1, "Snake Umbra", colossus);
    let vapors = t.hand(P0, "Consuming Vapors");
    cast_for(&mut t, P0, vapors, "BCCC", &[Entity::Player(P1)]);
    t.resolve_all();
    for c in [colossus, umbra] {
        assert_eq!(t.zone(c), Zone::Graveyard(P1));
    }
    // 6/7, and the Umbra's +1/+1.
    assert_eq!(t.life(P0), 28);
}

#[test]
fn umbra_armor_applies_before_anger_of_the_gods_exiles() {
    cr!("616.1g", "702.89a", "701.8a", "704.5g");
    ruling!(
        "Crab Umbra",
        "Umbra armor's effect is applied no matter why the enchanted creature would be destroyed: because it's been dealt lethal damage"
    );
    rulesguru!(899);
    let mut t = game(&[
        "Dross Crocodile",
        "Crab Umbra",
        "Anger of the Gods",
        "Murder",
    ]);
    let crocodile = t.battlefield(P1, "Dross Crocodile");
    let umbra = attach_new(&mut t, P1, "Crab Umbra", crocodile);
    let anger = t.hand(P0, "Anger of the Gods");
    cast_for(&mut t, P0, anger, "RRC", &[]);
    t.resolve_all();
    assert!(t.on_battlefield(crocodile));
    assert_eq!(marked(&t, crocodile), 0);
    assert_eq!(t.zone(umbra), Zone::Graveyard(P1));
    // It was dealt damage by Anger of the Gods: dying later this turn, it's exiled.
    respond(&mut t, P0, "Murder", "BBC", &[o(crocodile)]);
    assert_eq!(t.zone(crocodile), Zone::Exile);
}

#[test]
fn clever_impersonator_enters_untapped_as_an_artifact_after_a_cone_of_cold() {
    cr!("616.1c", "616.1f", "614.12");
    rulesguru!(972);
    // P0 rolled a 20: creatures P1 controls enter tapped until P0's next turn.
    for (copied, enters_tapped) in [("Eye of Ramos", false), ("Gray Ogre", true)] {
        let mut t = game(&["Cone of Cold", "Eye of Ramos", "Clever Impersonator"]);
        let original = t.battlefield(P1, copied);
        load_dice(&mut t, &[20]);
        let cone = t.hand(P0, "Cone of Cold");
        cast_for(&mut t, P0, cone, "UCCC", &[]);
        t.resolve_all();
        t.advance_to(P1, Step::PrecombatMain);
        t.answer_yes(P1, true);
        t.answer_choose(P1, &[o(original)]);
        let copy = cast_out(&mut t, P1, "Clever Impersonator", "UUCC", &[]);
        assert_eq!(t.obj_now(copy).chars.name, copied);
        assert_eq!(tapped(&t, copy), enters_tapped, "{copied}");
    }
}

#[test]
fn biogenic_upgrade_puts_nine_counters_on_winding_constrictor() {
    cr!("614.1a", "701.10e", "608.2c");
    ruling!(
        "Biogenic Upgrade",
        "Other cards that interact with putting counters on it will interact with this effect accordingly."
    );
    rulesguru!(1019);
    let mut t = game(&["Biogenic Upgrade", "Winding Constrictor"]);
    let snake = t.battlefield(P0, "Winding Constrictor");
    let upgrade = t.hand(P0, "Biogenic Upgrade");
    cast_for(&mut t, P0, upgrade, "GGCCCC", &[o(snake)]);
    t.resolve_all();
    // 3 + 1, then as many again + 1.
    assert_eq!(t.counters(snake, "+1/+1"), 9);
}

#[test]
fn a_creature_exiled_by_touch_of_the_void_has_no_afterlife() {
    cr!("614.6", "700.4", "702.135a");
    rulesguru!(1173);
    for (spell, mana, exiled) in [
        ("Touch of the Void", "RCC", true),
        ("Lightning Bolt", "R", false),
    ] {
        let mut t = game(&["Touch of the Void", "Ministrant of Obligation"]);
        let ministrant = t.battlefield(P1, "Ministrant of Obligation");
        respond(&mut t, P0, spell, mana, &[o(ministrant)]);
        t.resolve_all();
        assert_eq!(t.zone(ministrant) == Zone::Exile, exiled, "{spell}");
        let spirits = with_subtype(&t, P1, "Spirit").len();
        assert_eq!(spirits, if exiled { 0 } else { 2 }, "{spell}");
    }
}

#[test]
fn fathom_feeder_is_dealt_one_damage_by_torrent_of_lava_in_either_order() {
    cr!("616.1", "616.1f", "615.1");
    ruling!(
        "Gisela, Blade of Goldnight",
        "chooses the order in which to apply those effects."
    );
    rulesguru!(1423);
    for first in [0, 1] {
        let mut t = game(&[
            "Torrent of Lava",
            "Gisela, Blade of Goldnight",
            "Fathom Feeder",
        ]);
        t.battlefield(P1, "Gisela, Blade of Goldnight");
        let feeder = t.battlefield(P1, "Fathom Feeder");
        let torrent = t.hand(P0, "Torrent of Lava");
        add_mana(&mut t, P0, "RRCCCC");
        t.cast(P0, torrent).x(4).go();
        activate_containing(&mut t, P1, feeder, "Prevent the next 1 damage").unwrap();
        t.resolve();
        t.answer(P1, DecisionKind::Replacement, Answer::Index(first));
        t.resolve_all();
        assert_eq!(orders(&t, P1), 1, "{first}");
        // 4 less 1, less half rounded up; or 4 less half, less 1.
        assert_eq!(dealt_to(&t, o(feeder)), [1], "{first}");
    }
}

#[test]
fn containment_priest_exiles_arixmethes_whichever_effect_is_applied_first() {
    cr!("614.12", "616.1");
    interp!("entering-counters-dont-count-as-it-enters");
    ruling!(
        "Arixmethes, Slumbering Isle",
        "replacement effects that modify how creatures you control enter the battlefield will see Arixmethes entering as a creature rather than a land."
    );
    rulesguru!(1520);
    // (RulesGuru has the player choose: with the slumber counters applied first it would be
    // a land, which the Priest lets in.)
    for first in ["Containment Priest", "Arixmethes"] {
        let mut t = game(&[
            "Necromantic Summons",
            "Arixmethes, Slumbering Isle",
            "Containment Priest",
        ]);
        t.battlefield(P1, "Containment Priest");
        for _ in 0..2 {
            t.graveyard(P0, "Lightning Bolt");
        }
        let arixmethes = t.graveyard(P0, "Arixmethes, Slumbering Isle");
        let summons = t.hand(P0, "Necromantic Summons");
        prefer_replacement(&mut t, P0, first);
        cast_for(&mut t, P0, summons, "BCCCC", &[o(arixmethes)]);
        t.resolve_all();
        assert_eq!(orders(&t, P0), 1, "{first}");
        assert_eq!(t.zone(arixmethes), Zone::Exile, "{first}");
    }
}

#[test]
fn a_manifested_cloudskate_turned_up_has_no_fade_counters() {
    cr!("702.32a", "614.1c", "701.40a", "708.8");
    rulesguru!(1606);
    let mut t = game(&["Ethereal Ambush", "Cloudskate"]);
    let skate = stack_library(&mut t, P0, &["Cloudskate", "Forest"])[0];
    let ambush = t.hand(P0, "Ethereal Ambush");
    cast_for(&mut t, P0, ambush, "GUCCC", &[]);
    t.resolve_all();
    let skate = t.g.current(skate);
    assert!(t.obj_now(skate).face_down);
    add_mana(&mut t, P0, "UC");
    assert!(crate::r_s11_common::turn_face_up(&mut t, P0, skate));
    assert_eq!(t.obj_now(skate).chars.name, "Cloudskate");
    assert_eq!(t.counters(skate, "fade"), 0);
    // Nothing to remove at its controller's next upkeep: it's sacrificed.
    t.advance_to(P1, Step::Upkeep);
    assert!(t.on_battlefield(skate));
    t.advance_to(P0, Step::Upkeep);
    t.resolve_all();
    assert_eq!(t.zone(skate), Zone::Graveyard(P0));
}

#[test]
fn a_mountain_makes_green_or_black_with_hall_of_gemstone_and_contamination() {
    cr!("616.1", "616.1f", "614.5", "106.12b");
    rulesguru!(1713);
    for (first, black) in [("Hall of Gemstone", true), ("Contamination", false)] {
        let mut t = game(&["Hall of Gemstone", "Contamination"]);
        t.battlefield(P0, "Hall of Gemstone");
        let mountain = t.battlefield(P0, "Mountain");
        t.set_step(P0, Step::Untap);
        // Green.
        t.answer(P0, DecisionKind::Option, Answer::Index(4));
        t.advance_to(P0, Step::Upkeep);
        t.resolve_all();
        t.battlefield(P1, "Contamination");
        prefer_replacement(&mut t, P0, first);
        t.g.turn.priority = Some(P0);
        t.activate(P0, mountain, 0, &[]).unwrap();
        let mana =
            [ManaType::B, ManaType::G, ManaType::R].map(|m| crate::r_s24_common::pool(&t, P0, m));
        assert_eq!(mana, [u32::from(black), u32::from(!black), 0], "{first}");
    }
}

#[test]
fn a_dredged_draw_isnt_notion_thiefs() {
    cr!("616.1", "702.52a", "614.6");
    rulesguru!(2069);
    for dredged in [true, false] {
        let mut t = game(&["Notion Thief", "Nightmare Void", "Visions of Beyond"]);
        t.battlefield(P1, "Notion Thief");
        let void = t.graveyard(P0, "Nightmare Void");
        let visions = t.hand(P0, "Visions of Beyond");
        let library = t.library_size(P0);
        let theirs = t.hand_size(P1);
        let needle = if dredged { "redge" } else { "Notion Thief" };
        prefer_replacement(&mut t, P0, needle);
        t.answer_yes(P0, dredged);
        cast_for(&mut t, P0, visions, "U", &[]);
        t.resolve_all();
        assert_eq!(t.zone(void) == Zone::Hand(P0), dredged);
        assert_eq!(t.hand_size(P0), usize::from(dredged));
        assert_eq!(t.library_size(P0), library - if dredged { 2 } else { 0 });
        assert_eq!(t.hand_size(P1), theirs + usize::from(!dredged));
    }
}

#[test]
fn a_creature_you_cast_enters_untapped_for_an_opponent_under_your_uphill_battle() {
    cr!("701.18b", "614.1d", "616.1b");
    rulesguru!(3219);
    let mut t = game(&["Uphill Battle", "Raptor Companion", "Gather Specimens"]);
    t.battlefield(P0, "Uphill Battle");
    let raptor = t.hand(P0, "Raptor Companion");
    cast_for(&mut t, P0, raptor, "WC", &[]);
    respond(&mut t, P1, "Gather Specimens", "UUUCCC", &[]);
    t.resolve_all();
    assert_eq!(controller(&mut t, raptor), P1);
    assert!(!tapped(&t, raptor));
}

#[test]
fn a_creature_kalitas_exiles_doesnt_come_back_for_luminous_broodmoth() {
    cr!("614.6", "700.4");
    rulesguru!(3440);
    let mut t = game(&["Kalitas, Traitor of Ghet", "Luminous Broodmoth", "Murder"]);
    t.battlefield(P0, "Kalitas, Traitor of Ghet");
    t.battlefield(P1, "Luminous Broodmoth");
    let courser = t.battlefield(P1, "Nyxborn Courser");
    respond(&mut t, P0, "Murder", "BBC", &[o(courser)]);
    assert_eq!(waiting(&t), 0);
    assert_eq!(t.zone(courser), Zone::Exile);
    assert_eq!(token_names(&t, P0), ["Zombie Token"]);
}

#[test]
fn two_giselas_have_an_attacker_deal_three_or_two() {
    cr!("616.1", "616.1f", "615.1");
    ruling!(
        "Gisela, Blade of Goldnight",
        "If multiple replacement effects would modify how damage would be dealt, the player being dealt damage (or the controller of the permanent being dealt damage) chooses the order in which to apply those effects."
    );
    rulesguru!(3793);
    let mut dealt = BTreeSet::new();
    for first in [0, 1] {
        let mut t = game(&["Gisela, Blade of Goldnight", "Thraben Purebloods"]);
        t.battlefield(P0, "Gisela, Blade of Goldnight");
        t.battlefield(P1, "Gisela, Blade of Goldnight");
        let dog = t.battlefield(P0, "Thraben Purebloods");
        t.answer(P1, DecisionKind::Replacement, Answer::Index(first));
        fight(&mut t, &[(dog, Entity::Player(P1))], P1, &[]);
        dealt.insert(20 - t.life(P1));
    }
    // 3 doubled, less half; or 3 less half rounded up, doubled.
    assert_eq!(dealt, BTreeSet::from([2, 3]));
}

#[test]
fn a_regeneration_shield_replaces_one_of_fiery_confluences_three_destructions() {
    cr!("701.19a", "614.8", "700.2d");
    rulesguru!(6259);
    for (modes, survives) in [([2, 2, 2], false), ([1, 1, 2], true)] {
        let mut t = game(&["Fiery Confluence", "Bronze Sable", "Herbal Poultice"]);
        let sable = t.battlefield(P0, "Bronze Sable");
        let poultice = t.battlefield(P1, "Herbal Poultice");
        let confluence = t.hand(P0, "Fiery Confluence");
        add_mana(&mut t, P0, "RRCC");
        let targets = vec![o(sable); modes.iter().filter(|m| **m == 2).count()];
        t.cast(P0, confluence).modes(&modes).targets(&targets).go();
        add_mana(&mut t, P1, "CCC");
        activate_containing_at(&mut t, P1, poultice, "Regenerate", &[o(sable)]).unwrap();
        t.resolve_all();
        assert_eq!(t.on_battlefield(sable), survives, "{modes:?}");
    }
}
