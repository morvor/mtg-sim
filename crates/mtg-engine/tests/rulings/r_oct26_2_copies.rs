//! Rulings item rulings-oct26-2 — copies (CR 707): Dominion Infiltration and Mirror Universe
//! Intrusion, Gray and Adira and Reg Barclay, Blastoneuron, and Gwyndala's Equipment tokens
//! that become copies where they are.

use crate::r_oct26_1_common::{cast_resolve, e, named, plus1};
use crate::r_oct26_2_common::*;
use crate::r_p021_common::{assert_printed, dress, dressed_giant, legendary, red};
use crate::r_p030_common::draw;
use crate::r_s01_common::{creatures, supported, tokens};
use crate::r_s02_common::{create_token, destroy, target_candidates};
use crate::r_s04_common::add_mana;
use crate::r_s05_common::enter;
use crate::r_s06_common::{attach_new, attached_to};
use crate::r_s07_common::has_kw;
use crate::r_s08_common::mana_value;
use crate::r_s24_common::choose_creature_type;
use crate::r_s25_common::abilities_from;
use crate::r_s26_common::{modify_until_eot, new_tokens};
use crate::r_s29_common::{choose_modes, put_counters};
use mtg_engine::ability::Modification;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

fn color(c: Color) -> ColorSet {
    ColorSet::single(c)
}

// ---------------------------------------------------------------------------------------
// Dominion Infiltration and Mirror Universe Intrusion.
// ---------------------------------------------------------------------------------------

/// A spell that creates a token copy of each of P1's creatures it's cast at (or, for Mirror
/// Universe Intrusion with its kicker, of each creature P1 controls).
#[derive(Clone, Copy, PartialEq, Debug)]
enum Infiltrate {
    Dominion,
    Mirror,
    MirrorKicked,
}

const INFILTRATORS: [Infiltrate; 3] = [
    Infiltrate::Dominion,
    Infiltrate::Mirror,
    Infiltrate::MirrorKicked,
];

/// P0 casts the spell at P1's creature `of` and it resolves (the tokens' abilities are left on
/// the stack). Returns the token that's a copy of the creature named `name`.
fn infiltrate(t: &mut TestGame, how: Infiltrate, of: ObjectId, name: &str) -> ObjectId {
    let before = t.g.battlefield.clone();
    let card = match how {
        Infiltrate::Dominion => "Dominion Infiltration",
        _ => "Mirror Universe Intrusion",
    };
    supported(card);
    let card = t.hand(P0, card);
    match how {
        Infiltrate::Dominion => {
            add_mana(t, P0, ManaType::R, 4);
            t.cast(P0, card).x(1).target(of).go();
        }
        Infiltrate::Mirror => {
            add_mana(t, P0, ManaType::B, 2);
            add_mana(t, P0, ManaType::U, 1);
            t.cast(P0, card).kicked(false).target(of).go();
        }
        Infiltrate::MirrorKicked => {
            add_mana(t, P0, ManaType::B, 7);
            add_mana(t, P0, ManaType::U, 2);
            t.cast(P0, card).kicked(true).target(P1).go();
        }
    }
    t.resolve();
    let new = new_tokens(t, P0, &before);
    let theirs = creatures(t, P1).len();
    let expected = if how == Infiltrate::MirrorKicked {
        theirs
    } else {
        1
    };
    assert_eq!(new.len(), expected, "{how:?}: {}", t.dump_log());
    let made: Vec<ObjectId> = new
        .into_iter()
        .filter(|id| t.obj(*id).chars.name == name)
        .collect();
    assert_eq!(made.len(), 1, "{how:?}: {name}");
    made[0]
}

/// The listed exception: changeling (every creature type, with haste besides), or menace.
fn assert_exception(t: &TestGame, how: Infiltrate, token: ObjectId, own_type: &str) {
    let dominion = how == Infiltrate::Dominion;
    assert_eq!(has_kw(t, token, KeywordKind::Changeling), dominion);
    assert_eq!(has_kw(t, token, KeywordKind::Menace), !dominion);
    assert_eq!(has_kw(t, token, KeywordKind::Haste), dominion);
    let chars = &t.obj_now(token).chars;
    assert!(chars.has_subtype(own_type));
    assert_eq!(chars.has_subtype("Vulcan"), dominion);
}

#[test]
fn dominion_infiltration_copies_only_what_was_printed() {
    cr!("707.2", "707.9a", "702.73a");
    ruling!(
        "Dominion Infiltration",
        "Each token created by Dominion Infiltration copies exactly what was printed on the original creature and nothing else, with the listed exception (unless that creature is copying something else or is a token; see below)."
    );
    for how in INFILTRATORS {
        let mut t = TestGame::new(2);
        let giant = dressed_giant(&mut t, P1);
        let made = infiltrate(&mut t, how, giant, "Hill Giant");
        assert_printed(&t, made, "Hill Giant", red(), Some((3, 3)), true);
        assert_exception(&t, how, made, "Giant");
        // The exception is part of the copy: a copy of the token has it, and the haste, an
        // effect of the spell, isn't copied.
        let before = t.g.battlefield.clone();
        cast_resolve(&mut t, P0, "Cackling Counterpart", &[e(made)]);
        let again = new_tokens(&t, P0, &before)[0];
        assert!(!has_kw(&t, again, KeywordKind::Haste));
        let kw = if how == Infiltrate::Dominion {
            KeywordKind::Changeling
        } else {
            KeywordKind::Menace
        };
        assert!(has_kw(&t, again, kw));
    }
}

#[test]
fn infiltrating_a_token_copies_what_the_effect_that_made_it_said() {
    cr!("707.2", "111.3");
    ruling!(
        "Dominion Infiltration",
        "If a copied creature is a token, the token that's created copies the original characteristics of that token as stated by the effect that created that token, with the listed exception."
    );
    ruling!(
        "Mirror Universe Intrusion",
        "If a copied creature is a token, the token that's created copies the original characteristics of that token as stated by the effect that created that token, with the listed exception."
    );
    for how in INFILTRATORS {
        // A 1/1 white Soldier from Raise the Alarm, dressed up.
        let mut t = TestGame::new(2);
        cast_resolve(&mut t, P1, "Raise the Alarm", &[]);
        let theirs = tokens(&t, P1);
        destroy(&mut t, theirs[1]);
        dress(&mut t, P1, theirs[0]);
        assert_eq!(t.pt(theirs[0]), (8, 6));
        let made = infiltrate(&mut t, how, theirs[0], "Soldier Token");
        let white = color(Color::White);
        assert_printed(&t, made, "Soldier Token", white, Some((1, 1)), true);
        assert_exception(&t, how, made, "Soldier");
        // A token Croaking Counterpart made: "a copy of target non-Frog creature, except it's a
        // 1/1 green Frog".
        let mut t = TestGame::new(2);
        let giant = t.battlefield(P1, "Hill Giant");
        t.set_step(P1, Step::PrecombatMain);
        cast_resolve(&mut t, P1, "Croaking Counterpart", &[e(giant)]);
        t.set_step(P0, Step::PrecombatMain);
        destroy(&mut t, giant);
        let frog = tokens(&t, P1)[0];
        dress(&mut t, P1, frog);
        let made = infiltrate(&mut t, how, frog, "Hill Giant");
        let green = color(Color::Green);
        assert_printed(&t, made, "Hill Giant", green, Some((1, 1)), true);
        assert_exception(&t, how, made, "Frog");
        let giant_too = t.obj(made).chars.has_subtype("Giant");
        assert_eq!(giant_too, how == Infiltrate::Dominion);
    }
}

#[test]
fn infiltrating_a_copy_copies_what_it_copied() {
    cr!("707.2", "707.3");
    ruling!(
        "Dominion Infiltration",
        "If a copied creature is copying something else, then the token enters as whatever that creature copied, with the listed exception."
    );
    ruling!(
        "Mirror Universe Intrusion",
        "If a copied creature is copying something else, then the token enters as whatever that creature copied, with the listed exception."
    );
    for how in INFILTRATORS {
        let mut t = TestGame::new(2);
        let giant = t.battlefield(P0, "Hill Giant");
        t.answer_yes(P1, true);
        t.answer_choose(P1, &[e(giant)]);
        let clone = enter(&mut t, P1, "Clone");
        t.clear_answers();
        assert_eq!(t.obj(clone).chars.name, "Hill Giant");
        dress(&mut t, P1, clone);
        destroy(&mut t, giant);
        // (It doesn't enter as a Clone with a copy to choose.)
        let bears = t.battlefield(P0, "Grizzly Bears");
        t.answer_choose(P0, &[e(bears)]);
        let made = infiltrate(&mut t, how, clone, "Hill Giant");
        assert_printed(&t, made, "Hill Giant", red(), Some((3, 3)), true);
        assert_exception(&t, how, made, "Giant");
    }
}

// ---------------------------------------------------------------------------------------
// Gray and Adira, Reg Barclay: a copy of a creature you control, except it isn't legendary.
// ---------------------------------------------------------------------------------------

/// P0's Gray and Adira (at the beginning of combat, after a noncreature spell) or Reg Barclay
/// (as P0 draws a second card) creates a token that's a copy of P0's creature `of`. The
/// token's own abilities are left on the stack.
fn copy_mine(t: &mut TestGame, reg: bool, of: ObjectId) -> ObjectId {
    let name = if reg {
        "Reg Barclay, Fidgety Fantasist"
    } else {
        "Gray and Adira, Forever Joined"
    };
    supported(name);
    let source = t.battlefield(P0, name);
    if reg {
        t.answer_targets(P0, &[e(of)]);
        draw(t, P0, 2);
    } else {
        cast_resolve(t, P0, "Lightning Bolt", &[P1.into()]);
        t.answer_targets(P0, &[e(of)]);
        t.advance_to(P0, Step::BeginningOfCombat);
        t.settle();
    }
    assert_eq!(abilities_from(t, source).len(), 1, "{}", t.dump_log());
    let before = t.g.battlefield.clone();
    t.resolve();
    let new = new_tokens(t, P0, &before);
    assert_eq!(new.len(), 1, "{}", t.dump_log());
    // Its exceptions, and the haste it gains.
    assert!(!legendary(t, new[0]) && has_kw(t, new[0], KeywordKind::Haste));
    let chars = &t.obj(new[0]).chars;
    assert_eq!(chars.has_subtype("Illusion"), reg);
    new[0]
}

#[test]
fn enters_abilities_of_the_creature_gray_and_adira_copy_work() {
    cr!("707.2", "707.5", "603.6a");
    ruling!(
        "Gray and Adira, Forever Joined",
        "Any \"When [this creature] enters\" abilities of the copied creature will trigger when the token enters. Any \"As [this creature] enters\" or \"[This creature] enters with\" abilities of the copied creature will also work."
    );
    ruling!(
        "Reg Barclay, Fidgety Fantasist",
        "Any \"When [this creature] enters\" abilities of the copied creature will trigger when the token enters. Any \"As [this creature] enters\" or \"[This creature] enters with\" abilities of the copied creature will also work."
    );
    for reg in [false, true] {
        // Elvish Visionary: "When this creature enters, draw a card."
        let mut t = TestGame::new(2);
        let visionary = t.battlefield(P0, "Elvish Visionary");
        let made = copy_mine(&mut t, reg, visionary);
        assert_eq!(abilities_from(&t, made).len(), 1);
        let hand = t.hand_size(P0);
        t.resolve_all();
        assert_eq!(t.hand_size(P0), hand + 1);
        // Graft Surgeon "enters with a +1/+1 counter on it".
        let mut t = TestGame::new(2);
        let surgeon = t.battlefield(P0, "Graft Surgeon");
        let made = copy_mine(&mut t, reg, surgeon);
        assert_eq!((plus1(&t, surgeon), plus1(&t, made)), (0, 1));
        // Adaptive Automaton: "As this creature enters, choose a creature type. This creature is
        // the chosen type in addition to its other types. Other creatures you control of the
        // chosen type get +1/+1."
        let mut t = TestGame::new(2);
        let automaton = t.battlefield(P0, "Adaptive Automaton");
        choose_creature_type(&mut t, P0, "Elf");
        let made = copy_mine(&mut t, reg, automaton);
        assert!(t.obj(made).chars.has_subtype("Elf"));
        assert!(!t.obj(automaton).chars.has_subtype("Elf"));
        let elf = t.battlefield(P0, "Llanowar Elves");
        assert_eq!((t.pt(elf), t.pt(made)), ((2, 2), (2, 2)));
    }
}

#[test]
fn gray_and_adiras_token_copies_only_what_was_printed() {
    cr!("707.2", "707.9b", "704.5j");
    ruling!(
        "Gray and Adira, Forever Joined",
        "The token created by Gray and Adira's ability copies exactly what was printed on the original creature and nothing else, with the listed exception (unless that creature is copying something else or is a token; see below)."
    );
    let mut t = TestGame::new(2);
    let giant = dressed_giant(&mut t, P0);
    let made = copy_mine(&mut t, false, giant);
    assert_printed(&t, made, "Hill Giant", red(), Some((3, 3)), true);
    // The listed exception: Isamaru, Hound of Konda, a legendary 2/2.
    let mut t = TestGame::new(2);
    let isamaru = t.battlefield(P0, "Isamaru, Hound of Konda");
    dress(&mut t, P0, isamaru);
    let made = copy_mine(&mut t, false, isamaru);
    let white = color(Color::White);
    let name = "Isamaru, Hound of Konda";
    assert_printed(&t, made, name, white, Some((2, 2)), true);
    assert!(legendary(&t, isamaru));
    assert_eq!(named(&t, P0, name).len(), 2, "no \"legend rule\"");
}

// ---------------------------------------------------------------------------------------
// Blastoneuron: a token copy of a creature card exiled from your graveyard.
// ---------------------------------------------------------------------------------------

const BLASTONEURON: &str = "Blastoneuron";

/// Blastoneuron enters under P0's control and its ability, targeting the creature card `of` in
/// P0's graveyard, resolves. Returns the token (its abilities and Blastoneuron's last are
/// left on the stack).
fn blast(t: &mut TestGame, of: ObjectId) -> ObjectId {
    supported(BLASTONEURON);
    t.answer_targets(P0, &[e(of)]);
    enter(t, P0, BLASTONEURON);
    let before = t.g.battlefield.clone();
    t.resolve();
    assert_eq!(t.zone(of), Zone::Exile);
    let new = new_tokens(t, P0, &before);
    assert_eq!(new.len(), 1, "{}", t.dump_log());
    assert!(has_kw(t, new[0], KeywordKind::Haste));
    new[0]
}

#[test]
fn blastoneuron_counts_x_as_zero_in_a_graveyard() {
    cr!("202.3e", "107.3g", "107.3m");
    ruling!(
        "Blastoneuron",
        "If a creature card in a graveyard has {X} in its mana cost, X is 0 for the purpose of determining its mana value."
    );
    // Voracious Hydra ({X}{G}{G}), cast with X = 3 (mana value 5 as a spell), then dead: mana
    // value 2. Hill Giant ({3}{R}) is no target.
    let mut t = TestGame::new(2);
    let hydra = t.hand(P0, "Voracious Hydra");
    add_mana(&mut t, P0, ManaType::G, 5);
    choose_modes(&mut t, P0, &[0]);
    let spell = t.cast(P0, hydra).x(3).go();
    assert_eq!(mana_value(&t, spell), 5);
    t.resolve_all();
    assert_eq!(plus1(&t, spell), 6, "doubled");
    destroy(&mut t, spell);
    let hydra = t.g.current(spell);
    assert_eq!(t.zone(hydra), Zone::Graveyard(P0));
    assert_eq!(mana_value(&t, hydra), 2);
    t.graveyard(P0, "Hill Giant");
    let from = t.asked().len();
    choose_modes(&mut t, P0, &[0]);
    let made = blast(&mut t, hydra);
    assert_eq!(target_candidates(&t, P0, from)[0], [e(hydra)]);
    // The token enters with X = 0 +1/+1 counters: a 0/1.
    assert_eq!(t.pt(made), (0, 1));
    assert_eq!(mana_value(&t, made), 2);
}

#[test]
fn blastoneuron_triggers_once_for_cards_leaving_together() {
    cr!("603.2c");
    ruling!(
        "Blastoneuron",
        "If multiple cards leave your graveyard at the same time, Blastoneuron's last ability will trigger only once."
    );
    let mut t = TestGame::new(3);
    let leech = t.battlefield(P0, BLASTONEURON);
    for n in ["Hill Giant", "Forest", "Shock", "Sol Ring"] {
        t.graveyard(P0, n);
        t.graveyard(P1, n);
    }
    // Another player's graveyard: nothing.
    for (whose, triggers) in [(P1, 0), (P0, 1)] {
        // "Exile target player's graveyard."
        let crypt = t.battlefield(P2, "Tormod's Crypt");
        t.activate(P2, crypt, 0, &[whose.into()]).unwrap();
        t.resolve();
        assert_eq!(t.graveyard_size(whose), 0);
        assert_eq!(abilities_from(&t, leech).len(), triggers);
    }
    t.resolve_all();
    assert_eq!([P0, P1, P2].map(|p| t.life(p)), [21, 19, 19]);
    // One after the other: once each. Its own first ability makes a card leave too.
    let bears = t.graveyard(P0, "Grizzly Bears");
    let shock = t.graveyard(P0, "Shock");
    crate::r_s05_common::move_to(&mut t, shock, Zone::Hand(P0));
    blast(&mut t, bears);
    assert_eq!(abilities_from(&t, leech).len(), 2);
    t.resolve_all();
    // Two, and the second Blastoneuron's one.
    assert_eq!([P0, P1, P2].map(|p| t.life(p)), [24, 16, 16]);
}

#[test]
fn enters_abilities_of_the_card_blastoneuron_copies_work() {
    cr!("707.2", "707.5", "603.6a");
    ruling!(
        "Blastoneuron",
        "If the card copied by the token had any \"When [this creature] enters\" abilities, the token also has those abilities and those abilities will trigger. Similarly, any \"As [this creature] enters\" or \"[This creature] enters with\" abilities that the token has copied will also work."
    );
    let mut t = TestGame::new(2);
    let visionary = t.graveyard(P0, "Elvish Visionary");
    let made = blast(&mut t, visionary);
    assert_eq!(abilities_from(&t, made).len(), 1);
    t.resolve_all();
    assert_eq!(t.hand_size(P0), 1);
    let mut t = TestGame::new(2);
    let surgeon = t.graveyard(P0, "Graft Surgeon");
    let made = blast(&mut t, surgeon);
    assert_eq!(plus1(&t, made), 1);
    let mut t = TestGame::new(2);
    let automaton = t.graveyard(P0, "Adaptive Automaton");
    choose_creature_type(&mut t, P0, "Elf");
    let made = blast(&mut t, automaton);
    assert!(t.obj(made).chars.has_subtype("Elf"));
}

#[test]
fn blastoneurons_token_copies_the_card_not_what_it_was() {
    cr!("707.2", "400.7");
    ruling!(
        "Blastoneuron",
        "The token created by Blastoneuron's second ability copies exactly what was printed on the original card and nothing else. It doesn't copy information about the object that card was before it was put into that graveyard or before it was exiled."
    );
    // Trained Armodon (a green 3/3), dressed up when it died.
    let mut t = TestGame::new(2);
    let armodon = t.battlefield(P0, "Trained Armodon");
    dress(&mut t, P0, armodon);
    assert_eq!(t.pt(armodon), (10, 8));
    destroy(&mut t, armodon);
    let card = t.g.current(armodon);
    let made = blast(&mut t, card);
    let green = color(Color::Green);
    assert_printed(&t, made, "Trained Armodon", green, Some((3, 3)), true);
    // Phantasmal Image ({1}{U}, "You may have this creature enter as a copy of any creature on
    // the battlefield, except it's an Illusion in addition to its other types and it has
    // 'When this creature becomes the target of a spell or ability, sacrifice it.'"), which
    // was a Hill Giant: its token is a Phantasmal Image that enters as a copy of a creature
    // chosen now.
    let mut t = TestGame::new(2);
    let giant = t.battlefield(P1, "Hill Giant");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[e(giant)]);
    let image = enter(&mut t, P0, "Phantasmal Image");
    t.clear_answers();
    assert_eq!(t.obj(image).chars.name, "Hill Giant");
    destroy(&mut t, image);
    let card = t.g.current(image);
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[e(bears)]);
    let made = blast(&mut t, card);
    assert_eq!(t.obj(made).chars.name, "Grizzly Bears");
    assert!(t.obj(made).chars.has_subtype("Illusion"));
}

// ---------------------------------------------------------------------------------------
// Gwyndala: "{2}: Each Equipment token you control becomes a copy of target Equipment you
// control until end of turn."
// ---------------------------------------------------------------------------------------

const GWYNDALA: &str = "Gwyndala, the Progeny";
const HEIRLOOM: &str = "Neuroflux Heirloom";
const CRAGFLAME: &str = "Cragflame";

/// P0's Gwyndala with her Neuroflux Heirloom attached, and Mabel's Cragflame ("a legendary
/// colorless Equipment artifact token with 'Equipped creature gets +1/+1 and has vigilance,
/// trample, and haste' and equip {2}") attached to nothing.
struct Fleet {
    t: TestGame,
    gwyndala: ObjectId,
    heirloom: ObjectId,
    cragflame: ObjectId,
}

fn fleet() -> Fleet {
    supported(GWYNDALA);
    let mut t = TestGame::new(2);
    let gwyndala = enter(&mut t, P0, GWYNDALA);
    let mabel = enter(&mut t, P0, "Mabel, Heir to Cragflame");
    t.resolve_all();
    destroy(&mut t, mabel);
    let heirloom = named(&t, P0, HEIRLOOM)[0];
    let cragflame = named(&t, P0, CRAGFLAME)[0];
    assert_eq!(attached_to(&t, heirloom), Some(e(gwyndala)));
    assert_eq!(t.pt(gwyndala), (2, 2));
    Fleet {
        t,
        gwyndala,
        heirloom,
        cragflame,
    }
}

impl Fleet {
    /// Gwyndala's ability, targeting `of`, resolves.
    fn copy(&mut self, of: ObjectId) {
        add_mana(&mut self.t, P0, ManaType::C, 2);
        self.t.activate(P0, self.gwyndala, 0, &[e(of)]).unwrap();
        self.t.resolve();
    }

    /// Both tokens are artifact Equipment named `name`, of these colors, with only the printed
    /// characteristics; the Heirloom is still attached to Gwyndala, whose power and toughness
    /// are `pt`.
    fn assert_both(&self, name: &str, colors: ColorSet, pt: (i32, i32)) {
        for id in [self.heirloom, self.cragflame] {
            assert_printed(&self.t, id, name, colors, None, true);
            let o = self.t.obj(id);
            assert!(o.is(CardType::Artifact) && !o.is(CardType::Creature));
            assert_eq!(o.chars.subtypes.to_vec(), ["Equipment"]);
            assert!(o.is_token() && !legendary(&self.t, id));
        }
        assert_eq!(
            attached_to(&self.t, self.heirloom),
            Some(e(self.gwyndala)),
            "{name}"
        );
        assert_eq!(attached_to(&self.t, self.cragflame), None, "{name}");
        assert_eq!(self.t.pt(self.gwyndala), pt, "{name}");
    }
}

#[test]
fn equipment_tokens_becoming_copies_dont_enter() {
    cr!("707.4", "603.6a", "614.1c");
    ruling!(
        "Gwyndala, the Progeny",
        "Because the tokens aren't entering the battlefield when they become copies of the target Equipment, any \"When [this Equipment] enters\" or \"[This Equipment] enters with\" abilities of the copied permanent won't apply."
    );
    // Malefic Scythe "enters with a soul counter on it"; "Equipped creature gets +1/+1 for each
    // soul counter on this Equipment."
    let mut f = fleet();
    let scythe = enter(&mut f.t, P0, "Malefic Scythe");
    assert_eq!(f.t.counters(scythe, "soul"), 1);
    f.copy(scythe);
    f.assert_both("Malefic Scythe", color(Color::Black), (1, 1));
    // Maul of the Skyclaves: "When this Equipment enters, attach it to target creature you
    // control. Equipped creature gets +2/+2 and has flying and first strike."
    let mut f = fleet();
    let maul = f.t.battlefield(P0, "Maul of the Skyclaves");
    f.copy(maul);
    assert_eq!(f.t.stack_len(), 0, "{}", f.t.dump_log());
    f.assert_both("Maul of the Skyclaves", color(Color::White), (3, 3));
}

#[test]
fn x_is_zero_for_equipment_tokens_that_become_copies() {
    cr!("707.2", "107.3g", "202.3e");
    ruling!(
        "Gwyndala, the Progeny",
        "If the copied Equipment has {X} in its mana cost, X is 0."
    );
    // Sigil of Distinction ({X}, "enters with X charge counters on it"; "Equipped creature gets
    // +1/+1 for each charge counter on this Equipment"), cast with X = 3.
    let mut f = fleet();
    let sigil = f.t.hand(P0, "Sigil of Distinction");
    add_mana(&mut f.t, P0, ManaType::C, 3);
    let sigil = f.t.cast(P0, sigil).x(3).go();
    assert_eq!(mana_value(&f.t, sigil), 3);
    f.t.resolve_all();
    let sigil = f.t.g.current(sigil);
    assert_eq!(f.t.counters(sigil, counters::CHARGE), 3);
    f.copy(sigil);
    f.assert_both("Sigil of Distinction", ColorSet::NONE, (1, 1));
    assert_eq!(mana_value(&f.t, f.heirloom), 0);
    // Fractal Harness ({X}{2}{G}), cast with X = 2: "When this Equipment enters, create a 0/0
    // green and blue Fractal creature token. Put X +1/+1 counters on it ..."
    let mut f = fleet();
    let harness = f.t.hand(P0, "Fractal Harness");
    add_mana(&mut f.t, P0, ManaType::G, 5);
    let harness = f.t.cast(P0, harness).x(2).go();
    f.t.resolve_all();
    let harness = f.t.g.current(harness);
    f.copy(harness);
    assert_eq!(f.t.stack_len(), 0);
    f.assert_both("Fractal Harness", color(Color::Green), (1, 1));
    assert_eq!(mana_value(&f.t, f.heirloom), 3);
    assert_eq!(named(&f.t, P0, "Fractal Token").len(), 1);
}

#[test]
fn equipment_tokens_copy_a_token_as_it_was_created() {
    cr!("707.2", "111.3");
    ruling!(
        "Gwyndala, the Progeny",
        "If the copied Equipment is a token, then each Equipment token you control copies the original characteristics of that token as stated by the effect that created that token."
    );
    // The Heirloom itself, blue until end of turn and with a counter: "Equipped creature gets
    // +1/+1" and equip {2}, and Cragflame is one now.
    let mut f = fleet();
    let (heirloom, cragflame) = (f.heirloom, f.cragflame);
    let blue = Modification::SetColors(color(Color::Blue));
    modify_until_eot(&mut f.t, heirloom, vec![blue]);
    put_counters(&mut f.t, heirloom, counters::CHARGE, 1);
    f.copy(heirloom);
    assert_printed(&f.t, cragflame, HEIRLOOM, ColorSet::NONE, None, true);
    assert!(!legendary(&f.t, cragflame));
    // Attached, it gives +1/+1 and nothing else.
    add_mana(&mut f.t, P0, ManaType::C, 2);
    let gwyndala = f.gwyndala;
    f.t.activate(P0, cragflame, 0, &[e(gwyndala)]).unwrap();
    f.t.resolve_all();
    assert_eq!(f.t.pt(gwyndala), (3, 3));
    assert!(!has_kw(&f.t, gwyndala, KeywordKind::Trample));
    // Until end of turn.
    f.t.advance_to(P1, Step::Upkeep);
    assert_eq!(f.t.obj(cragflame).chars.name, CRAGFLAME);
    assert!(legendary(&f.t, cragflame));
    assert!(has_kw(&f.t, gwyndala, KeywordKind::Trample));
    assert_eq!(f.t.pt(gwyndala), (3, 3));
    // The other way round there are two legendary Cragflames, and one is put into its
    // owner's graveyard.
    let mut f = fleet();
    let (heirloom, cragflame, gwyndala) = (f.heirloom, f.cragflame, f.gwyndala);
    f.t.answer_choose(P0, &[e(heirloom)]);
    f.copy(cragflame);
    assert_eq!(named(&f.t, P0, CRAGFLAME), [heirloom]);
    assert!(has_kw(&f.t, gwyndala, KeywordKind::Trample));
    assert_eq!(f.t.pt(gwyndala), (2, 2));
}

#[test]
fn equipment_tokens_copy_what_a_copy_copied() {
    cr!("707.2", "707.3");
    ruling!(
        "Gwyndala, the Progeny",
        "If the copied Equipment is copying something else, then the Equipment tokens become copies of whatever that permanent copied."
    );
    // Sculpting Steel ("You may have this artifact enter as a copy of any artifact on the
    // battlefield") as Bonesplitter ("Equipped creature gets +2/+0").
    let mut f = fleet();
    let splitter = f.t.battlefield(P1, "Bonesplitter");
    f.t.answer_yes(P0, true);
    f.t.answer_choose(P0, &[e(splitter)]);
    let steel = enter(&mut f.t, P0, "Sculpting Steel");
    f.t.clear_answers();
    assert_eq!(f.t.obj(steel).chars.name, "Bonesplitter");
    destroy(&mut f.t, splitter);
    f.copy(steel);
    f.assert_both("Bonesplitter", ColorSet::NONE, (3, 1));
}

#[test]
fn equipment_tokens_copy_only_what_was_printed() {
    cr!("707.2", "707.4", "611.2c", "514.2");
    ruling!(
        "Gwyndala, the Progeny",
        "The Equipment tokens copy exactly what was printed on the original Equipment and nothing else (unless that Equipment is copying something else or is a token; see below)."
    );
    // Bonesplitter: tapped, with two charge counters, green until end of turn, and with Ensoul
    // Artifact on it ("Enchanted artifact is a creature with base power and toughness 5/5 in
    // addition to its other types").
    let mut f = fleet();
    let splitter = f.t.battlefield(P0, "Bonesplitter");
    f.t.g.tap(splitter);
    put_counters(&mut f.t, splitter, counters::CHARGE, 2);
    let green = Modification::SetColors(color(Color::Green));
    modify_until_eot(&mut f.t, splitter, vec![green]);
    attach_new(&mut f.t, P0, "Ensoul Artifact", splitter);
    assert_eq!(f.t.pt(splitter), (5, 5));
    // An opponent's Equipment token isn't yours; nor is a Treasure an Equipment.
    let theirs = enter(&mut f.t, P1, "Mabel, Heir to Cragflame");
    f.t.resolve_all();
    let treasure = create_token(&mut f.t, P0, "Treasure");
    f.copy(splitter);
    f.assert_both("Bonesplitter", ColorSet::NONE, (3, 1));
    assert_eq!(named(&f.t, P1, CRAGFLAME).len(), 1);
    assert!(f.t.on_battlefield(theirs));
    assert!(f.t.obj(treasure).chars.has_subtype("Treasure"));
    // A token that comes later stays itself.
    enter(&mut f.t, P0, "Mabel, Heir to Cragflame");
    f.t.resolve_all();
    assert_eq!(named(&f.t, P0, CRAGFLAME).len(), 1);
    // The cleanup step gives the tokens back their own characteristics.
    f.t.advance_to(P1, Step::Upkeep);
    assert_eq!(f.t.obj(f.heirloom).chars.name, HEIRLOOM);
    assert_eq!(attached_to(&f.t, f.heirloom), Some(e(f.gwyndala)));
    assert_eq!(f.t.pt(f.gwyndala), (2, 2));
}
