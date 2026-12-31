//! CR 601.3e: what an effect asks of the spell a card is cast as ("if the spell's mana value is
//! less than the number of Mountains you control", "if it's an instant or sorcery spell", "a
//! spell with mana value 4 or less") is asked of each spell the card could be cast as, judged
//! alone: a half of a split card (CR 709.3a) or a Room (CR 709.5), an adventurer card and its
//! Adventure (CR 716.3a), an omen card and its Omen (CR 721.3a), each face of a modal
//! double-faced card (CR 712.8c), a prototype card and its prototype (CR 719.3a). The card can
//! be cast as those that qualify, also if the card as it is (a split card's combined mana
//! value, CR 202.3d) doesn't, and not as another, even if the card does. An effect that lets
//! "an instant or sorcery card" be cast asks the same; one that asks something of a card first
//! ("If it's red, you may cast it") asks it of the card as it is.

use crate::r105_util::card_from_text;
use mtg_engine::decision::{Action, Answer, Decision, SpecialAction};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

/// The spells a card can be cast as, with their mana values.
type Spells = &'static [(&'static str, u32)];

/// A card of each kind, with every spell it can be cast as from exile without paying its mana
/// cost, and that spell's mana value (X is 0, CR 107.3b, 202.3e).
const CARDS: &[(&str, Spells)] = &[
    // Split cards, of mana value 4, 5 and 3 off the stack.
    ("Fire // Ice", &[("Fire", 2), ("Ice", 2)]),
    ("Assault // Battery", &[("Assault", 1), ("Battery", 4)]),
    // (Both halves only from a hand, CR 702.102a.)
    ("Wear // Tear", &[("Wear", 2), ("Tear", 1)]),
    // (The half with aftermath only from a graveyard, CR 702.127a.)
    ("Cut // Ribbons", &[("Cut", 2)]),
    // A Room, of mana value 11 off the stack.
    (
        "Cramped Vents // Access Maze",
        &[("Cramped Vents", 4), ("Access Maze", 7)],
    ),
    // Adventurer cards.
    (
        "Giant Killer // Chop Down",
        &[("Giant Killer", 1), ("Chop Down", 3)],
    ),
    (
        "Bonecrusher Giant // Stomp",
        &[("Bonecrusher Giant", 3), ("Stomp", 2)],
    ),
    // An omen card.
    (
        "Whirlwing Stormbrood // Dynamic Soar",
        &[("Whirlwing Stormbrood", 5), ("Dynamic Soar", 3)],
    ),
    // Modal double-faced cards; the back of the last is a land, which can't be cast.
    (
        "Valki, God of Lies // Tibalt, Cosmic Impostor",
        &[("Valki, God of Lies", 2), ("Tibalt, Cosmic Impostor", 7)],
    ),
    (
        "Cosima, God of the Voyage // The Omenkeel",
        &[("Cosima, God of the Voyage", 3), ("The Omenkeel", 2)],
    ),
    (
        "Shatterskull Smashing // Shatterskull, the Hammer Pass",
        &[("Shatterskull Smashing", 2)],
    ),
    // A prototype card.
    (
        "Blitz Automaton",
        &[("Blitz Automaton", 7), ("Blitz Automaton", 3)],
    ),
    // A transforming double-faced card is cast with its front face up (CR 712.8).
    (
        "Delver of Secrets // Insectile Aberration",
        &[("Delver of Secrets", 1)],
    ),
    // A preparation card can't be cast as what's in its inset frame (CR 723.3).
    ("Encouraging Aviator // Jump", &[("Encouraging Aviator", 3)]),
    // {X}{R}; no mana cost (CR 202.3a); an ordinary card.
    ("Blaze", &[("Blaze", 1)]),
    ("Ancestral Vision", &[("Ancestral Vision", 0)]),
    ("Grizzly Bears", &[("Grizzly Bears", 2)]),
];

/// The names of the instant and sorcery spells of [`CARDS`].
const INSTANTS_AND_SORCERIES: &[&str] = &[
    "Fire",
    "Ice",
    "Assault",
    "Battery",
    "Wear",
    "Tear",
    "Cut",
    "Ribbons",
    "Chop Down",
    "Stomp",
    "Dynamic Soar",
    "Shatterskull Smashing",
    "Blaze",
    "Ancestral Vision",
];

/// A game in which every spell of [`CARDS`] has a legal target. (Shock, in exile, is none of the
/// cards an effect names.)
fn board() -> TestGame {
    let mut t = TestGame::new(2);
    t.exile(P0, "Shock");
    t.battlefield(P0, "Runeclaw Bear");
    t.battlefield(P1, "Craw Wurm");
    t.battlefield(P1, "Ornithopter");
    t.battlefield(P1, "Glorious Anthem");
    t
}

fn mana(t: &mut TestGame, each: u32) {
    for m in [
        ManaType::W,
        ManaType::U,
        ManaType::B,
        ManaType::R,
        ManaType::G,
    ] {
        t.g.players[0].mana_pool.add_type(m, each);
    }
}

fn no_mana(t: &mut TestGame) {
    t.g.players[0].mana_pool = Default::default();
}

/// P0 casts `spell` from their hand.
fn cast(t: &mut TestGame, spell: &str) {
    let s = t.hand(P0, spell);
    mana(t, 6);
    t.cast(P0, s).go();
    no_mana(t);
    t.settle();
}

/// The spell on top of the stack: "Stomp 2".
fn top_spell(t: &TestGame) -> Option<String> {
    let top = *t.g.stack.last()?;
    let o = t.g.obj(top);
    o.is_spell()
        .then(|| format!("{} {}", o.chars.name, t.g.mana_value_of(top)))
}

/// What P0 was asked about casting or playing something since the log of questions was `from`
/// long: each question, with the options if there were any.
fn questions(t: &TestGame, from: usize) -> Vec<String> {
    let asked = t.asked().split_off(from).into_iter();
    let text = |d: Decision| match d {
        Decision::YesNo { prompt, .. } | Decision::ChooseEntities { prompt, .. } => prompt,
        Decision::ChooseOption {
            prompt, options, ..
        } => format!("{prompt}: {}", options.join(", ")),
        d => format!("{d:?}"),
    };
    let mut q: Vec<String> = asked
        .filter(|(p, _)| *p == P0)
        .map(|(_, d)| text(d))
        .collect();
    q.retain(|q| {
        let q = q.to_lowercase();
        // (Not whether to reveal it first: Powerbalance.)
        (q.contains("cast ") || q.contains("play ")) && !q.starts_with("you may reveal")
    });
    q
}

/// The spells the card of `setup` can be cast as when the top object of the stack resolves,
/// each cast once. Where there's none, nothing is asked, and where there's one, P0 may
/// decline to cast it; without a cast, the card ends up in `rest`.
fn castable(setup: &dyn Fn() -> (TestGame, ObjectId), rest: Zone) -> Vec<String> {
    castable_and(setup, rest, &|_, _| ())
}

/// As [`castable`]; `cast` looks at the game after each spell is cast, given its mana value.
fn castable_and(
    setup: &dyn Fn() -> (TestGame, ObjectId),
    rest: Zone,
    cast: &dyn Fn(&TestGame, u32),
) -> Vec<String> {
    let mut spells: Vec<String> = Vec::new();
    for i in 0.. {
        let (mut t, card) = setup();
        let (from, before) = (t.asked().len(), t.stack_len());
        // (Whichever way it's asked whether to cast it.)
        t.answer_yes(P0, true);
        t.answer_choose_moved(P0, &[card.into()]);
        t.answer(P0, DecisionKind::Option, Answer::Index(i));
        t.g.resolve_top();
        if t.zone(card) != Zone::Stack {
            assert_eq!(
                questions(&t, from),
                Vec::<String>::new(),
                "asked for nothing"
            );
            assert_eq!(t.zone(card), rest, "{}", t.dump_log());
            assert_eq!(i, 0, "an option that can't be taken");
            return spells;
        }
        assert_eq!(
            t.stack_len(),
            before,
            "one spell, in place of what resolved"
        );
        spells.push(top_spell(&t).expect("a spell"));
        cast(&t, t.g.mana_value_of(t.g.stack[before - 1]));
        let options = t
            .asked()
            .split_off(from)
            .into_iter()
            .find_map(|(_, d)| match d {
                Decision::ChooseOption { options, .. } => Some(options.len()),
                _ => None,
            });
        if i + 1 >= options.unwrap_or(1) {
            break;
        }
    }
    let (mut t, card) = setup();
    t.answer_yes(P0, false);
    t.answer_choose(P0, &[]);
    t.g.resolve_top();
    assert_eq!(t.zone(card), rest, "declined: {}", t.dump_log());
    spells
}

/// The spells of `spells` that satisfy `ok`.
fn those(spells: Spells, ok: impl Fn(&(&'static str, u32)) -> bool) -> Vec<String> {
    let each = spells.iter().filter(|s| ok(s));
    each.map(|(name, mv)| format!("{name} {mv}")).collect()
}

/// The amounts on both sides of each mana value of `spells`.
fn around(spells: Spells) -> Vec<u32> {
    let each = spells
        .iter()
        .flat_map(|(_, mv)| [mv.saturating_sub(1), *mv, mv + 1]);
    let mut v: Vec<u32> = each.collect();
    v.sort();
    v.dedup();
    v
}

/// What a card can be cast as with an effect that lets it be cast: from anywhere but a graveyard,
/// not the half with aftermath (CR 702.127a), and only from its owner's hand both halves of a
/// card with fuse (CR 702.102a).
#[test]
fn the_spells_a_card_can_be_cast_as() {
    cr!("709.3", "712.8", "712.8b", "716.3", "719.3", "721.3", "723.3", "702.102a", "702.127a");
    for (card, spells) in CARDS {
        for zone in [
            Zone::Exile,
            Zone::Graveyard(P0),
            Zone::Hand(P0),
            Zone::Hand(P1),
        ] {
            let mut t = board();
            let c = match zone {
                Zone::Graveyard(p) => t.graveyard(p, card),
                Zone::Hand(p) => t.hand(p, card),
                _ => t.exile(P0, card),
            };
            t.g.recompute();
            let ways = mtg_engine::casting::ways_to_cast(&t.g, P0, c);
            let spell = |way| {
                let chars = t.g.option_characteristics(c, way);
                let mv = chars.mana_cost.as_ref().map_or(0, |m| m.mana_value());
                format!("{} {mv}", chars.name)
            };
            let got: Vec<String> = ways.iter().map(spell).collect();
            let mut want = those(spells, |_| true);
            match (*card, zone) {
                ("Cut // Ribbons", Zone::Graveyard(_)) => want.push("Ribbons 2".into()),
                ("Wear // Tear", Zone::Hand(P0)) => want.push("Wear // Tear 3".into()),
                _ => (),
            }
            assert_eq!(got, want, "{card}, {zone:?}");
        }
    }
}

// --- "if the spell's mana value is ...", of a card exiled from the library --------------------

/// Solstice Revelations is on the stack; P0 controls `mountains` Mountains and has `card` under
/// a Forest on top of their library.
fn solstice(mountains: u32, card: &str) -> (TestGame, ObjectId) {
    let mut t = board();
    t.lands(P0, "Mountain", mountains as usize);
    let c = t.library_top(P0, card);
    t.library_top(P0, "Forest");
    cast(&mut t, "Solstice Revelations");
    (t, c)
}

#[test]
fn solstice_revelations_asks_each_spell_the_card_could_be() {
    cr!("601.3e", "202.3d", "709.3a", "712.8c", "716.3a", "719.3a", "721.3a", "723.3", "107.3b");
    ruling!(
        "Assault // Battery",
        "consider only the characteristics of the half you're casting"
    );
    ruling!(
        "Cramped Vents // Access Maze",
        "consider only the characteristics of the door you're casting"
    );
    ruling!(
        "Cut // Ribbons",
        "from any zone other than a graveyard, you can't cast the half with aftermath"
    );
    ruling!(
        "Bonecrusher Giant // Stomp",
        "use only its alternative characteristics to determine whether it's legal to cast that spell"
    );
    ruling!(
        "Whirlwing Stormbrood // Dynamic Soar",
        "use only its alternative characteristics to determine whether it’s legal to cast that spell"
    );
    ruling!(
        "Valki, God of Lies // Tibalt, Cosmic Impostor",
        "consider only the characteristics of the face you're playing and ignore the other face's characteristics"
    );
    ruling!(
        "Blitz Automaton",
        "use only its prototype characteristics to determine whether it's legal to cast it"
    );
    ruling!(
        "Encouraging Aviator // Jump",
        "Preparation cards can only be cast with their base characteristics."
    );
    for (card, spells) in CARDS {
        for m in around(spells) {
            let got = castable(&|| solstice(m, card), Zone::Hand(P0));
            let want = those(spells, |(_, mv)| *mv < m);
            assert_eq!(got, want, "{card}, {m} Mountains");
        }
    }
}

/// Bre of Clan Stoutarm's ability is on the stack; P0 gained `life` life this turn and has
/// `card` under a Forest on top of their library.
fn bre(life: u32, card: &str) -> (TestGame, ObjectId) {
    let mut t = board();
    t.battlefield(P0, "Bre of Clan Stoutarm");
    let c = t.library_top(P0, card);
    t.library_top(P0, "Forest");
    t.set_step(P0, Step::PostcombatMain);
    t.g.gain_life(P0, life);
    t.advance_to(P0, Step::End);
    t.settle();
    assert_eq!(t.stack_len(), 1, "Bre's ability triggered");
    (t, c)
}

#[test]
fn bre_of_clan_stoutarm_asks_each_spell_the_card_could_be() {
    cr!("601.3e", "202.3d", "709.3a", "712.8c", "716.3a", "719.3a", "721.3a", "723.3", "107.3b");
    ruling!(
        "Wear // Tear",
        "the resulting spell is multicolored. If only one half is cast, the spell is the color of that half"
    );
    for (card, spells) in CARDS {
        // (She triggers only if life was gained.)
        for life in around(spells).into_iter().filter(|l| *l > 0) {
            let got = castable(&|| bre(life, card), Zone::Hand(P0));
            let want = those(spells, |(_, mv)| *mv <= life);
            assert_eq!(got, want, "{card}, {life} life");
        }
    }
}

/// For each card of [`CARDS`], the spells it can be cast as are those that satisfy `ok`.
fn each_card(
    what: &str,
    setup: &dyn Fn(&str) -> (TestGame, ObjectId),
    ok: &dyn Fn(&str, u32) -> bool,
    rest: Zone,
) {
    for (card, spells) in CARDS {
        let got = castable(&|| setup(card), rest);
        let want = those(spells, |(name, mv)| ok(name, *mv));
        assert_eq!(got, want, "{what}: {card}");
    }
}

#[test]
fn the_amount_is_read_as_the_effect_resolves() {
    cr!("608.2h", "601.3e");
    const GIANT: &str = "Bonecrusher Giant // Stomp";
    let mountains = |change: &dyn Fn(&mut TestGame)| {
        let setup = || {
            let (mut t, c) = solstice(3, GIANT);
            change(&mut t);
            (t, c)
        };
        castable(&setup, Zone::Hand(P0))
    };
    // Cast with three Mountains: Stomp's 2 is less than that, the creature's 3 isn't.
    assert_eq!(mountains(&|_| ()), ["Stomp 2"]);
    // One is gone as it resolves, or there's one more.
    let less = |t: &mut TestGame| {
        let m = t.named_on_battlefield("Mountain")[0];
        let to = Zone::Graveyard(P0);
        t.g.move_object(m, to, mtg_engine::events::MoveCause::Effect, None);
    };
    assert_eq!(mountains(&less), Vec::<String>::new());
    let more = |t: &mut TestGame| {
        t.battlefield(P0, "Mountain");
    };
    assert_eq!(mountains(&more), ["Bonecrusher Giant 3", "Stomp 2"]);
    // Life gained with Bre's ability on the stack counts, life lost doesn't.
    let gained = |change: &dyn Fn(&mut TestGame)| {
        let setup = || {
            let (mut t, c) = bre(2, GIANT);
            change(&mut t);
            (t, c)
        };
        castable(&setup, Zone::Hand(P0))
    };
    assert_eq!(gained(&|_| ()), ["Stomp 2"]);
    let more = |t: &mut TestGame| {
        t.g.gain_life(P0, 1);
        t.g.lose_life(P0, 5);
    };
    assert_eq!(gained(&more), ["Bonecrusher Giant 3", "Stomp 2"]);
}

/// What P0 is asked about casting `card` as Solstice Revelations resolves with `mountains`
/// Mountains, answering yes.
fn asked(mountains: u32, card: &str) -> Vec<String> {
    let (mut t, _) = solstice(mountains, card);
    let from = t.asked().len();
    t.answer_yes(P0, true);
    t.g.resolve_top();
    questions(&t, from)
}

#[test]
fn only_the_spells_that_qualify_are_offered() {
    cr!("601.3e", "608.2d", "709.3", "716.3", "719.3");
    // Both: whether to cast the card, then as what.
    assert_eq!(
        asked(4, "Bonecrusher Giant // Stomp"),
        [
            "Cast Bonecrusher Giant without paying its mana cost?",
            "Choose what to cast: Cast Bonecrusher Giant, Cast Stomp"
        ]
    );
    // One of them: it's named.
    assert_eq!(
        asked(3, "Bonecrusher Giant // Stomp"),
        ["Cast Stomp without paying its mana cost?"]
    );
    assert_eq!(
        asked(3, "Valki, God of Lies // Tibalt, Cosmic Impostor"),
        ["Cast Valki, God of Lies without paying its mana cost?"]
    );
    assert_eq!(
        asked(4, "Assault // Battery"),
        ["Cast Assault without paying its mana cost?"]
    );
    assert_eq!(
        asked(4, "Blitz Automaton"),
        ["Cast Blitz Automaton (prototype) without paying its mana cost?"]
    );
    // None: nothing is asked.
    assert_eq!(asked(2, "Bonecrusher Giant // Stomp"), Vec::<String>::new());
}

/// Solstice Revelations is on the stack, with `mountains` Mountains and `card` on top of the
/// library, in a game that `prepare` set up.
fn solstice_in(
    prepare: &dyn Fn(&mut TestGame),
    mountains: usize,
    card: &str,
) -> (TestGame, ObjectId) {
    let mut t = TestGame::new(2);
    prepare(&mut t);
    t.lands(P0, "Mountain", mountains);
    let c = t.library_top(P0, card);
    cast(&mut t, "Solstice Revelations");
    (t, c)
}

#[test]
fn a_spell_that_cant_be_cast_isnt_offered_and_the_card_goes_to_the_hand() {
    cr!("601.2c", "601.3", "601.3a", "608.2d", "118.8", "118.9d", "601.2f", "702.61a");
    ruling!(
        "Solstice Revelations",
        "If the card has any mandatory additional costs, such as sacrificing a creature, those must be paid to cast the card."
    );
    let hand = Zone::Hand(P0);
    let none = Vec::<String>::new();
    let nothing = |_: &mut TestGame| ();
    // No creature with power 4 or greater for Chop Down, no creature at all for Murder.
    let giant_killer = || solstice_in(&nothing, 9, "Giant Killer // Chop Down");
    assert_eq!(castable(&giant_killer, hand), ["Giant Killer 1"]);
    assert_eq!(castable(&|| solstice_in(&nothing, 9, "Murder"), hand), none);
    // "As an additional cost to cast this spell, sacrifice a creature."
    let theirs = |t: &mut TestGame| {
        t.battlefield(P1, "Craw Wurm");
    };
    let both = |t: &mut TestGame| {
        t.battlefield(P1, "Craw Wurm");
        t.battlefield(P0, "Grizzly Bears");
    };
    let bones = |b: &dyn Fn(&mut TestGame)| castable(&|| solstice_in(b, 9, "Bone Splinters"), hand);
    assert_eq!(bones(&theirs), none);
    assert_eq!(bones(&both), ["Bone Splinters 1"]);
    // Noncreature spells cost {1} more: with no mana, only the creature spell can be cast.
    let taxed = |tapped: bool| {
        let setup = || {
            let thalia = |t: &mut TestGame| {
                t.battlefield(P1, "Thalia, Guardian of Thraben");
            };
            let (mut t, c) = solstice_in(&thalia, 4, "Bonecrusher Giant // Stomp");
            for m in t.named_on_battlefield("Mountain") {
                t.g.obj_mut(m).tapped = tapped;
            }
            (t, c)
        };
        castable(&setup, hand)
    };
    assert_eq!(taxed(true), ["Bonecrusher Giant 3"]);
    assert_eq!(taxed(false), ["Bonecrusher Giant 3", "Stomp 2"]);
    // "Your opponents can't cast spells with even mana values", "... from anywhere other than
    // their hands".
    let under = |who: &str, card: &str| {
        let theirs = |t: &mut TestGame| {
            t.battlefield(P1, who);
        };
        castable(&|| solstice_in(&theirs, 9, card), hand)
    };
    let giant = "Bonecrusher Giant // Stomp";
    assert_eq!(under("Void Winnower", giant), ["Bonecrusher Giant 3"]);
    assert_eq!(under("Void Winnower", "Assault // Battery"), ["Assault 1"]);
    assert_eq!(under("Void Winnower", "Grizzly Bears"), none);
    assert_eq!(under("Drannith Magistrate", giant), none);
    // Rashmi: "Whenever you cast your first spell each turn, reveal the top card of your library.
    // You may cast it without paying its mana cost if it's a spell with lesser mana value." None
    // can be cast while a spell with split second is on the stack.
    let first = |spell: &str| {
        let setup = || {
            let mut t = board();
            t.battlefield(P0, "Rashmi, Eternities Crafter");
            let c = t.library_top(P0, "Elvish Mystic");
            cast(&mut t, spell);
            assert_eq!(t.stack_len(), 2, "Rashmi's ability triggered");
            (t, c)
        };
        castable(&setup, hand)
    };
    assert_eq!(first("Sudden Shock"), none);
    assert_eq!(first("Lightning Strike"), ["Elvish Mystic 1"]);
}

#[test]
fn an_alternative_cost_cant_be_chosen_and_x_is_0() {
    cr!("118.9a", "107.3b", "202.3e");
    ruling!(
        "Solstice Revelations",
        "If you cast a card \"without paying its mana cost,\" you can't choose to cast it for any alternative costs."
    );
    ruling!(
        "Solstice Revelations",
        "If the exiled card has {X} in its mana cost, you must choose 0 as the value of X when casting it without paying its mana cost."
    );
    // Mulldrifter ({4}{U}, evoke {2}{U}) isn't evoked, nor is it cast for less.
    assert_eq!(
        asked(6, "Mulldrifter"),
        ["Cast Mulldrifter without paying its mana cost?"]
    );
    assert_eq!(asked(5, "Mulldrifter"), Vec::<String>::new());
    // Hydroid Krasis ({X}{G}{U}) is a spell with mana value 2.
    assert_eq!(asked(2, "Hydroid Krasis"), Vec::<String>::new());
    let krasis = castable(&|| solstice(3, "Hydroid Krasis"), Zone::Hand(P0));
    assert_eq!(krasis, ["Hydroid Krasis 2"]);
}

// --- The same words on other cards -------------------------------------------------------------

#[test]
fn breaching_dragonstorm_and_beseech_the_mirror_judge_the_spell() {
    cr!("601.3e", "202.3d", "406.3b", "601.3f", "702.166a");
    ruling!(
        "Fire // Ice",
        "If an effect allows you to cast a spell with certain characteristics, consider only the characteristics of the half you're casting."
    );
    // "... if that spell's mana value is 8 or less": also a Room of mana value 11.
    let breaching = |card: &str| {
        let mut t = board();
        let c = t.library_top(P0, card);
        t.library_top(P0, "Forest");
        t.enter(P0, "Breaching Dragonstorm");
        t.settle();
        (t, c)
    };
    each_card("8 or less", &breaching, &|_, mv| mv <= 8, Zone::Hand(P0));
    // "... exile it face down ... if that spell's mana value is 4 or less": the player who
    // exiled it may look at it, and it's judged as the spells it would be, face up.
    let beseech = |card: &str| {
        let mut t = board();
        t.g.players[0].library.clear();
        let c = t.library_top(P0, card);
        let bargain = t.battlefield(P0, "Mox Sapphire");
        t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(true));
        t.answer_choose(P0, &[bargain.into()]);
        cast(&mut t, "Beseech the Mirror");
        assert!(!t.on_battlefield(bargain), "bargained");
        t.answer_choose_moved(P0, &[c.into()]);
        (t, c)
    };
    each_card("4 or less", &beseech, &|_, mv| mv <= 4, Zone::Hand(P0));
}

#[test]
fn a_spell_with_lesser_mana_value_or_less_than_the_number_of_artifacts() {
    cr!("601.3e", "202.3d", "608.2h");
    // Rashmi, Eternities Crafter: "... if it's a spell with lesser mana value" than the first
    // spell cast (4, 0, 1).
    for (first, n) in [("Hill Giant", 4), ("Memnite", 0), ("Elvish Mystic", 1)] {
        let rashmi = |card: &str| {
            let mut t = board();
            t.battlefield(P0, "Rashmi, Eternities Crafter");
            let c = t.library_top(P0, card);
            cast(&mut t, first);
            assert_eq!(t.stack_len(), 2, "Rashmi's ability triggered");
            (t, c)
        };
        each_card("lesser", &rashmi, &|_, mv| mv < n, Zone::Hand(P0));
    }
    // Rashmi and Ragavan: "... if it's a spell with mana value less than the number of
    // artifacts you control", the Treasure just created included.
    for n in [1, 3] {
        let rashmi = |card: &str| {
            let mut t = board();
            t.battlefield(P0, "Rashmi and Ragavan");
            for _ in 1..n {
                t.battlefield(P0, "Mox Sapphire");
            }
            let c = t.library_top(P1, card);
            t.answer_targets(P0, &[P1.into()]);
            cast(&mut t, "Hill Giant");
            assert_eq!(t.stack_len(), 2, "the ability triggered");
            (t, c)
        };
        each_card("artifacts", &rashmi, &|_, mv| mv < n, Zone::Exile);
    }
}

/// Rashmi and Ragavan: "exile the top card of target opponent's library ... Then you may cast the
/// exiled card without paying its mana cost if it's a spell with ...": not a card the ability
/// exiled on an earlier turn, which is still in exile.
#[test]
fn the_exiled_card_is_the_one_exiled_now() {
    cr!("400.7j", "601.3e", "608.2d");
    ruling!(
        "Rashmi and Ragavan",
        "If you don’t cast the card at all, it remains exiled."
    );
    for (second, want) in [("Forest", vec![]), ("Elvish Mystic", vec!["Elvish Mystic"])] {
        let mut t = board();
        t.battlefield(P0, "Rashmi and Ragavan");
        for _ in 0..4 {
            t.battlefield(P0, "Mox Sapphire");
        }
        t.set_step(P0, Step::PrecombatMain);
        let trigger = |t: &mut TestGame, card: &str| {
            let c = t.library_top(P1, card);
            t.answer_targets(P0, &[P1.into()]);
            cast(t, "Hill Giant");
            assert_eq!(t.stack_len(), 2, "the ability triggered");
            let from = t.asked().len();
            t.answer_yes(P0, false);
            t.g.resolve_top();
            t.resolve_all();
            assert_eq!(t.zone(c), Zone::Exile);
            questions(t, from)
        };
        let first = trigger(&mut t, "Grizzly Bears");
        assert_eq!(first, ["Cast Grizzly Bears without paying its mana cost?"]);
        t.advance_to(P1, Step::End);
        t.advance_to(P0, Step::PrecombatMain);
        let want: Vec<String> = want
            .iter()
            .map(|c| format!("Cast {c} without paying its mana cost?"))
            .collect();
        assert_eq!(trigger(&mut t, second), want, "{second}");
    }
}

#[test]
fn if_its_an_instant_or_sorcery_spell() {
    cr!("601.3e", "709.4c", "716.3a", "721.3a", "702.127a");
    ruling!(
        "Giant Killer // Chop Down",
        "The spell's color, mana cost, mana value, and so on are determined by only those alternative characteristics."
    );
    ruling!(
        "Jace's Mindseeker",
        "you can cast one of those instant or sorcery cards from that zone"
    );
    ruling!(
        "Cut // Ribbons",
        "If another effect allows you to cast a split card with aftermath from a graveyard, you may cast either half."
    );
    let such = |name: &str, _: u32| INSTANTS_AND_SORCERIES.contains(&name);
    // Galvanoth: "You may cast it without paying its mana cost if it's an instant or sorcery
    // spell." A creature card with an Adventure or an Omen can be cast as that.
    let galvanoth = |card: &str| {
        let mut t = board();
        t.battlefield(P0, "Galvanoth");
        let c = t.library_top(P0, card);
        t.set_step(P1, Step::End);
        t.advance_to(P0, Step::Upkeep);
        t.settle();
        assert_eq!(t.stack_len(), 1, "Galvanoth's ability triggered");
        t.answer_yes(P0, true); // look at it
        (t, c)
    };
    each_card("Galvanoth", &galvanoth, &such, Zone::Library(P0));
    // Jace's Mindseeker: "... an instant or sorcery spell from among them": the milled cards,
    // in the graveyard or, with Rest in Peace, in exile.
    for exiled in [false, true] {
        let jace = |card: &str| {
            let mut t = board();
            if exiled {
                t.battlefield(P1, "Rest in Peace");
            }
            let c = t.library_top(P1, card);
            t.answer_targets(P0, &[P1.into()]);
            t.enter(P0, "Jace's Mindseeker");
            t.settle();
            (t, c)
        };
        let rest = match exiled {
            true => Zone::Exile,
            false => Zone::Graveyard(P1),
        };
        for (card, spells) in CARDS {
            let mut want = those(spells, |(name, mv)| such(name, *mv));
            if card.starts_with("Cut") && !exiled {
                want.push("Ribbons 2".into());
            }
            assert_eq!(castable(&|| jace(card), rest), want, "{card}, {exiled}");
        }
    }
}

#[test]
fn a_prototyped_spell_is_another_spell() {
    cr!("719.3", "719.3a", "719.3b", "601.3e");
    ruling!(
        "Blitz Automaton",
        "if an effect allows you to cast an artifact card without paying its mana cost, you could either cast Blitz Automaton normally, or as a prototyped spell"
    );
    ruling!(
        "Blitz Automaton",
        "Its color and mana value are determined by that mana cost."
    );
    const AUTOMATON: &str = "Blitz Automaton";
    let prototyped = |mv: u32| those(&[(AUTOMATON, 7), (AUTOMATON, 3)], |(_, n)| *n <= mv);
    for n in [2, 3, 6, 7] {
        // Commander Spock: "... if that spell's mana value is equal to or less than the number
        // of differently named lands you control".
        let spock = || {
            let mut t = board();
            let names = [
                "Forest",
                "Island",
                "Plains",
                "Swamp",
                "Mountain",
                "Wastes",
                "Snow-Covered Forest",
            ];
            for land in names.iter().take(n as usize) {
                t.battlefield(P0, land);
            }
            let c = t.library_top(P0, AUTOMATON);
            t.enter(P0, "Commander Spock");
            t.settle();
            (t, c)
        };
        assert_eq!(
            castable(&spock, Zone::Hand(P0)),
            prototyped(n),
            "Spock, {n}"
        );
        // Electrodominance: "You may cast a spell with mana value X or less from your hand".
        let electrodominance = || {
            let mut t = board();
            let c = t.hand(P0, AUTOMATON);
            let s = t.hand(P0, "Electrodominance");
            mana(&mut t, 6);
            t.cast(P0, s).x(n.into()).target(P1).go();
            no_mana(&mut t);
            (t, c)
        };
        let got = castable(&electrodominance, Zone::Hand(P0));
        assert_eq!(got, prototyped(n), "Electrodominance, {n}");
        // Villainous Wealth: "any number of spells with mana value X or less from among them".
        let wealth = || {
            let mut t = board();
            t.g.players[1].library.clear();
            let c = t.library_top(P1, AUTOMATON);
            let s = t.hand(P0, "Villainous Wealth");
            mana(&mut t, 6);
            t.cast(P0, s).x(n.into()).target(P1).go();
            no_mana(&mut t);
            (t, c)
        };
        assert_eq!(castable(&wealth, Zone::Exile), prototyped(n), "Wealth, {n}");
    }
}

/// Ziatora's Envoy has dealt `damage` combat damage to a player, `card` is on top of P0's
/// library, and its ability is on the stack.
fn envoy(damage: u32, card: &str) -> (TestGame, ObjectId) {
    let mut t = board();
    let envoy = t.battlefield(P0, "Ziatora's Envoy");
    let c = t.library_top(P0, card);
    t.set_step(P0, Step::CombatDamage);
    t.g.deal_damage(envoy, P1.into(), damage, true);
    t.settle();
    assert_eq!(t.stack_len(), 1, "the ability triggered");
    (t, c)
}

#[test]
fn play_a_land_or_cast_a_spell_judges_each_face() {
    cr!("601.3e", "712.8c", "305.2b", "202.3e");
    ruling!(
        "Shatterskull Smashing // Shatterskull, the Hammer Pass",
        "you may play or cast a modal double-faced card with any face that fits the criteria of that effect"
    );
    const SMASHING: &str = "Shatterskull Smashing // Shatterskull, the Hammer Pass";
    // "You may play a land from the top of your library or cast a spell with mana value less
    // than or equal to the damage dealt from the top of your library".
    for damage in [1, 2, 3] {
        for (card, spells) in CARDS.iter().filter(|(c, _)| *c != SMASHING) {
            let got = castable(&|| envoy(damage, card), Zone::Hand(P0));
            let want = those(spells, |(_, mv)| *mv <= damage);
            assert_eq!(got, want, "{card}, {damage} damage");
        }
    }
    // A card with a land face can be played as that whatever the damage, and as a spell whose
    // mana value is 2 if that's not too much.
    let played = |damage, i| {
        let (mut t, c) = envoy(damage, SMASHING);
        let from = t.asked().len();
        t.answer_choose(P0, &[c.into()]);
        t.answer(P0, DecisionKind::Option, Answer::Index(i));
        t.g.resolve_top();
        let q = questions(&t, from);
        (
            t.zone(c),
            q.into_iter()
                .filter(|q| q.contains(": "))
                .collect::<Vec<_>>(),
        )
    };
    assert_eq!(played(1, 0), (Zone::Battlefield, vec![]));
    let either =
        "Choose how to play it: Cast Shatterskull Smashing, Play Shatterskull, the Hammer Pass";
    assert_eq!(played(2, 0), (Zone::Stack, vec![either.into()]));
    assert_eq!(played(2, 1), (Zone::Battlefield, vec![either.into()]));
    // The land can't be played once one has been this turn.
    let (mut t, c) = envoy(1, SMASHING);
    t.g.player_mut(P0).lands_played_this_turn = 1;
    let from = t.asked().len();
    t.g.resolve_top();
    assert_eq!(questions(&t, from), Vec::<String>::new());
    assert_eq!(t.zone(c), Zone::Hand(P0));
}

#[test]
fn a_spell_from_among_the_cards_an_opponent_chose() {
    cr!("608.2g", "305.9", "601.3e", "716.3a", "702.127a", "702.102a");
    // Extract Brain: "You may cast a spell from among them", in that player's hand still.
    let extract = |card: &str| {
        let mut t = board();
        let c = t.hand(P1, card);
        let s = t.hand(P0, "Extract Brain");
        mana(&mut t, 6);
        t.answer_choose(P1, &[c.into()]);
        t.cast(P0, s).x(1).target(P1).go();
        no_mana(&mut t);
        (t, c)
    };
    each_card("Extract Brain", &extract, &|_, _| true, Zone::Hand(P1));
    // Neither a land nor a spell without a legal target is offered (no creature card is in P0's
    // graveyard).
    for card in ["Forest", "Raise Dead"] {
        let got = castable(&|| extract(card), Zone::Hand(P1));
        assert_eq!(got, Vec::<String>::new(), "{card}");
    }
}

#[test]
fn a_spell_an_effect_finds_isnt_offered_if_it_cant_be_cast() {
    cr!("601.2c", "608.2d", "702.85a", "701.57a", "601.3e");
    // With no creature with power 4 or greater, Giant Killer can't be cast as Chop Down; with
    // no artifact or enchantment, Naturalize can't be cast.
    let cards = [
        ("Giant Killer // Chop Down", vec!["Giant Killer 1"]),
        ("Naturalize", vec![]),
    ];
    for (card, want) in cards {
        // Cascade, of a spell with mana value 4: the card goes to the bottom of the library.
        let cascade = || {
            let mut t = TestGame::new(2);
            let c = t.library_top(P0, card);
            t.library_top(P0, "Forest");
            cast(&mut t, "Bloodbraid Elf");
            assert_eq!(t.stack_len(), 2, "cascade triggered");
            (t, c)
        };
        assert_eq!(castable(&cascade, Zone::Library(P0)), want, "cascade");
        // Discover 3: to the hand.
        let discover = || {
            let mut t = TestGame::new(2);
            let c = t.library_top(P0, card);
            t.library_top(P0, "Forest");
            cast(&mut t, "Geological Appraiser");
            t.g.resolve_top();
            t.settle();
            assert_eq!(t.stack_len(), 1, "the ability triggered");
            (t, c)
        };
        assert_eq!(castable(&discover, Zone::Hand(P0)), want, "discover");
    }
    // Powerbalance: "... you may cast that card without paying its mana cost if the two spells
    // have the same mana value": Chop Down's, not the creature's.
    let powerbalance = |power: &str| {
        let setup = || {
            let mut t = TestGame::new(2);
            t.battlefield(P0, power);
            t.battlefield(P0, "Powerbalance");
            let c = t.library_top(P0, "Giant Killer // Chop Down");
            let s = t.hand(P1, "Divination");
            t.lands(P1, "Island", 3);
            t.set_step(P1, Step::PrecombatMain);
            t.cast(P1, s).go();
            t.settle();
            assert_eq!(t.stack_len(), 2, "Powerbalance triggered");
            t.answer_yes(P0, true); // reveal it
            (t, c)
        };
        castable(&setup, Zone::Library(P0))
    };
    assert_eq!(powerbalance("Craw Wurm"), ["Chop Down 3"]);
    assert_eq!(powerbalance("Grizzly Bears"), Vec::<String>::new());
}

/// What P0 is asked about casting or playing something as the top object of the stack resolves,
/// saying yes each time.
fn asks(t: &mut TestGame) -> Vec<String> {
    let from = t.asked().len();
    t.g.resolve_top();
    questions(t, from)
}

#[test]
fn the_question_names_the_only_thing_the_card_can_be_played_as() {
    cr!("608.2d", "601.3e", "701.57a", "702.85a", "712.8c", "716.3a", "305.2b", "701.18b");
    // Bonecrusher Giant has mana value 3 and Stomp 2; "You can't cast creature spells" (Steel
    // Golem, once the creature with the ability was cast) leaves Stomp.
    let found = |creature: &str, enters: bool| {
        let mut t = TestGame::new(2);
        t.library_top(P0, "Bonecrusher Giant // Stomp");
        cast(&mut t, creature);
        if enters {
            t.g.resolve_top();
            t.settle();
        }
        t.battlefield(P0, "Steel Golem");
        asks(&mut t)
    };
    assert_eq!(
        found("Geological Appraiser", true),
        ["Discover: cast Stomp without paying its mana cost?"]
    );
    assert_eq!(
        found("Bloodbraid Elf", false),
        ["Cast Stomp without paying its mana cost?"]
    );
    // Powerbalance, for a spell with mana value 3: Chop Down, not Giant Killer (1).
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Craw Wurm");
    t.battlefield(P0, "Powerbalance");
    t.library_top(P0, "Giant Killer // Chop Down");
    let s = t.hand(P1, "Divination");
    t.lands(P1, "Island", 3);
    t.set_step(P1, Step::PrecombatMain);
    t.cast(P1, s).go();
    t.settle();
    assert_eq!(
        asks(&mut t),
        ["Cast Chop Down without paying its mana cost?"]
    );
    // Djinn of Wishes: "Reveal the top card of your library. You may play that card without
    // paying its mana cost. If you don't, exile it." With no land played this turn, or one.
    let wish = |card: &str, lands_played: u32| {
        let mut t = TestGame::new(2);
        let djinn = t.enter(P0, "Djinn of Wishes");
        let c = t.library_top(P0, card);
        mana(&mut t, 2);
        t.activate(P0, djinn, 0, &[]).unwrap();
        no_mana(&mut t);
        t.g.player_mut(P0).lands_played_this_turn = lands_played;
        let q = asks(&mut t);
        (q.join(" / "), t.zone(c))
    };
    let (stack, land, exile) = (Zone::Stack, Zone::Battlefield, Zone::Exile);
    let bears = "Cast Grizzly Bears without paying its mana cost?";
    assert_eq!(wish("Grizzly Bears", 0), (bears.into(), stack));
    assert_eq!(wish("Forest", 0), ("Play Forest?".into(), land));
    assert_eq!(wish("Forest", 1), (String::new(), exile));
    // A modal double-faced card with a land on its back, and a land with an Adventure.
    let smashing = "Shatterskull Smashing // Shatterskull, the Hammer Pass";
    let either = "Play Shatterskull Smashing without paying its mana cost? / Choose how to play \
                  it: Cast Shatterskull Smashing, Play Shatterskull, the Hammer Pass";
    assert_eq!(wish(smashing, 0), (either.into(), stack));
    let cast = "Cast Shatterskull Smashing without paying its mana cost?";
    assert_eq!(wish(smashing, 1), (cast.into(), stack));
    let lindblum = "Lindblum, Industrial Regency // Mage Siege";
    let either = "Play Lindblum, Industrial Regency without paying its mana cost? / Choose how \
                  to play it: Cast Mage Siege, Play Lindblum, Industrial Regency";
    assert_eq!(wish(lindblum, 0), (either.into(), stack));
    let cast = "Cast Mage Siege without paying its mana cost?";
    assert_eq!(wish(lindblum, 1), (cast.into(), stack));
    // "Counter target spell unless its controller pays {1}": there's no spell to target.
    let jwari = "Jwari Disruption // Jwari Ruins";
    assert_eq!(wish(jwari, 0), ("Play Jwari Ruins?".into(), land));
    assert_eq!(wish(jwari, 1), (String::new(), exile));
}

/// Where a keyword's ability lets the player cast "it", they're asked only if they can, by the
/// name of the only spell it could be if there's one.
#[test]
fn a_keywords_ability_offers_only_spells_that_can_be_cast() {
    cr!("608.2d", "601.3", "601.2h", "702.35a", "702.62a", "702.88a", "702.94a", "310.12b");
    ruling!(
        "Staggershock",
        "If you are unable to cast a card from exile this way, or you choose not to, nothing happens when the delayed triggered ability resolves. The card remains exiled for the rest of the game"
    );
    let (stack, exile) = (Zone::Stack, Zone::Exile);
    let nothing = String::new();
    // P1's Drannith Magistrate: "Your opponents can't cast spells from anywhere other than their
    // hands."
    let magistrate = |t: &mut TestGame, there: bool| {
        if there {
            t.battlefield(P1, "Drannith Magistrate");
        }
    };
    // What P0 is asked in their next upkeep, and where `card` is then.
    let next_upkeep = |t: &mut TestGame, card: ObjectId| {
        t.advance_to(P1, Step::Upkeep);
        t.advance_to(P0, Step::Upkeep);
        let from = t.asked().len();
        t.resolve_all();
        (questions(t, from).join(" / "), t.zone(card))
    };
    // Suspend: "When the last time counter is removed from this card, if it's exiled, you may
    // play it without paying its mana cost if able. If you don't, it remains exiled."
    let suspended = |there: bool| {
        let mut t = TestGame::new(2);
        t.lands(P0, "Mountain", 1);
        let bolt = t.hand(P0, "Rift Bolt");
        let suspend = Action::Special(SpecialAction::Suspend { card: bolt });
        t.g.turn.priority = Some(P0);
        t.g.perform_action(P0, suspend).unwrap();
        magistrate(&mut t, there);
        next_upkeep(&mut t, bolt)
    };
    let bolt = "Cast Rift Bolt without paying its mana cost?";
    assert_eq!(suspended(false), (bolt.into(), Zone::Graveyard(P0)));
    assert_eq!(suspended(true), (nothing.clone(), exile));
    // Rebound: "at the beginning of your next upkeep, you may cast this card from exile without
    // paying its mana cost."
    let rebounds = |there: bool| {
        let mut t = TestGame::new(2);
        let shock = t.hand(P0, "Staggershock");
        mana(&mut t, 1);
        t.cast(P0, shock).target(P1).go();
        t.resolve_all();
        magistrate(&mut t, there);
        next_upkeep(&mut t, shock)
    };
    let shock = "Cast Staggershock without paying its mana cost?";
    assert_eq!(rebounds(false), (shock.into(), Zone::Graveyard(P0)));
    assert_eq!(rebounds(true), (nothing.clone(), exile));
    // Given to Cut // Ribbons, whose other half can't be cast from exile (CR 702.127a).
    let cut = |creatures: usize| {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Cast Through Time");
        for _ in 0..creatures {
            t.battlefield(P1, "Grizzly Bears");
        }
        let cut = t.hand(P0, "Cut // Ribbons");
        mana(&mut t, 1);
        t.cast(P0, cut).method(CastMethod::Half(0)).go();
        t.resolve_all();
        next_upkeep(&mut t, cut)
    };
    let again = "Cast Cut without paying its mana cost?";
    assert_eq!(cut(2), (again.into(), Zone::Graveyard(P0)));
    assert_eq!(cut(1), (nothing.clone(), exile));
    // Madness {R}: "its owner may cast it by paying [cost] rather than paying its mana cost. If
    // that player doesn't, they put this card into their graveyard."
    let discarded = |lands: usize| {
        let mut t = TestGame::new(2);
        let imp = t.battlefield(P0, "Putrid Imp");
        t.lands(P0, "Mountain", lands);
        let temper = t.hand(P0, "Fiery Temper");
        t.answer_choose(P0, &[temper.into()]);
        t.activate(P0, imp, 0, &[]).unwrap();
        t.settle();
        (asks(&mut t).join(" / "), t.zone(temper))
    };
    let temper = "Cast Fiery Temper for its madness cost?";
    assert_eq!(discarded(1), (temper.into(), stack));
    assert_eq!(discarded(0), (nothing.clone(), Zone::Graveyard(P0)));
    // Miracle {R}, and miracle {2} given by Lorehold, the Historian.
    let drawn = |giver: Option<&str>, card: &str, lands: usize, theirs: &[&str]| {
        let mut t = TestGame::new(2);
        if let Some(giver) = giver {
            t.battlefield(P0, giver);
        }
        for permanent in theirs {
            t.battlefield(P1, permanent);
        }
        t.lands(P0, "Mountain", lands);
        let c = t.library_top(P0, card);
        t.answer_yes(P0, true); // reveal it
        t.g.draw_cards(P0, 1);
        t.settle();
        assert_eq!(t.stack_len(), 1, "its miracle ability triggered");
        (asks(&mut t).join(" / "), t.zone(c))
    };
    let wrath = "Cast Thunderous Wrath for its miracle cost?";
    assert_eq!(
        drawn(None, "Thunderous Wrath", 1, &[]),
        (wrath.into(), stack)
    );
    assert_eq!(
        drawn(None, "Thunderous Wrath", 0, &[]),
        (nothing.clone(), Zone::Hand(P0))
    );
    let lorehold = |theirs: &[&str]| {
        let giver = Some("Lorehold, the Historian");
        drawn(giver, "Wear // Tear", 2, theirs)
    };
    let wear = "Cast Wear for its miracle cost?";
    assert_eq!(lorehold(&["Ornithopter"]), (wear.into(), stack));
    let any = "Cast Wear // Tear for its miracle cost? / Choose what to cast: Cast Wear, Cast \
               Tear, Cast Wear // Tear";
    assert_eq!(
        lorehold(&["Ornithopter", "Glorious Anthem"]),
        (any.into(), stack)
    );
    // A defeated Siege: "exile it, then you may cast it transformed without paying its mana cost".
    let defeated = |there: bool| {
        let mut t = TestGame::new(2);
        let bears = t.battlefield(P0, "Grizzly Bears");
        let siege = t.enter(P0, "Invasion of Innistrad // Deluge of the Dead");
        t.resolve_all();
        magistrate(&mut t, there);
        t.g.deal_damage(bears, siege.into(), 5, false);
        t.settle();
        assert_eq!(t.stack_len(), 1, "its last defense counter was removed");
        (asks(&mut t).join(" / "), t.zone(siege))
    };
    let deluge = "Cast Deluge of the Dead without paying its mana cost?";
    assert_eq!(defeated(false), (deluge.into(), stack));
    assert_eq!(defeated(true), (nothing, exile));
}

/// So too where another effect's words let a player cast a card: only cards that can be cast are
/// offered.
#[test]
fn an_effect_offers_only_cards_that_can_be_cast() {
    cr!("608.2d", "601.3", "601.2h", "118.9", "701.23a", "708.4");
    // The Face of Boe: "You may cast a spell with suspend from your hand. If you do, pay its
    // suspend cost rather than its mana cost.": {R} for Rift Bolt, {U} for Ancestral Vision.
    let boe = |lands: &[&str]| -> Vec<String> {
        let mut t = TestGame::new(2);
        let boe = t.battlefield(P0, "The Face of Boe");
        t.hand(P0, "Rift Bolt");
        t.hand(P0, "Ancestral Vision");
        t.hand(P0, "Shock");
        for land in lands {
            t.lands(P0, land, 1);
        }
        t.activate(P0, boe, 0, &[]).unwrap();
        let from = t.asked().len();
        t.g.resolve_top();
        let offered = t.asked().split_off(from).into_iter().find_map(|(_, d)| {
            let Decision::ChooseEntities { candidates, .. } = d else {
                return None;
            };
            let cards = candidates.iter().filter_map(|c| c.object());
            Some(cards.map(|c| t.obj(c).chars.name.to_string()).collect())
        });
        offered.unwrap_or_default()
    };
    assert_eq!(
        boe(&["Island", "Mountain"]),
        ["Rift Bolt", "Ancestral Vision"]
    );
    assert_eq!(boe(&["Mountain"]), ["Rift Bolt"]);
    assert_eq!(boe(&["Forest"]), Vec::<String>::new());
    // Panglacial Wurm ({5}{G}{G}): "While you're searching your library, you may cast this card
    // from your library."
    let wurm = |forests: usize| {
        let mut t = TestGame::new(2);
        t.library_top(P0, "Forest");
        t.library_top(P0, "Panglacial Wurm");
        t.lands(P0, "Forest", forests);
        let growth = t.hand(P0, "Rampant Growth");
        t.cast(P0, growth).go();
        asks(&mut t)
    };
    assert_eq!(wurm(9), ["Cast Panglacial Wurm from your library?"]);
    assert_eq!(wurm(8), Vec::<String>::new());
    // Illusionary Mask: "you may cast that card face down as a 2/2 creature spell without paying
    // its mana cost", though not while "You can't cast creature spells".
    let mask = |golem: bool| {
        let mut t = TestGame::new(2);
        let mask = t.battlefield(P0, "Illusionary Mask");
        let ogre = t.hand(P0, "Gray Ogre");
        t.lands(P0, "Mountain", 3);
        if golem {
            t.battlefield(P0, "Steel Golem");
        }
        t.answer(P0, DecisionKind::X, Answer::Number(3));
        t.answer_choose(P0, &[ogre.into()]);
        t.activate(P0, mask, 0, &[]).unwrap();
        (asks(&mut t), t.zone(ogre))
    };
    let face_down = "Cast it face down as a 2/2 creature spell?";
    assert_eq!(mask(false), (vec![face_down.into()], Zone::Stack));
    assert_eq!(mask(true), (vec![], Zone::Hand(P0)));
}

/// Ripple: "you may cast any of those cards with the same name as this spell without paying their
/// mana costs", with Thrumming Stone ("Spells you cast have ripple 4.").
#[test]
fn ripple_casts_any_half_of_a_card_with_the_spells_name() {
    cr!("702.60a", "709.4a", "201.2a", "716.4", "601.3e");
    interp!("ripple-casts-any-half-of-a-card-with-the-name");
    ruling!(
        "Thrumming Stone",
        "If you cast half of a split card (for example, Hit) and reveal another one of those split cards when the ripple ability resolves (for example, Hit // Run), you may cast either half of that split card (Hit or Run) without paying its mana cost."
    );
    let front = CastMethod::Normal;
    let ripple = |t: &mut TestGame, card: &str, method: &CastMethod, revealed: &str| {
        t.battlefield(P0, "Thrumming Stone");
        let c = t.library_top(P0, revealed);
        let s = t.hand(P0, card);
        mana(t, 7);
        t.cast(P0, s).method(method.clone()).go();
        no_mana(t);
        t.settle();
        assert_eq!(t.stack_len(), 2, "ripple triggered");
        t.answer_yes(P0, true); // reveal the cards
        c
    };
    let cast = |card: &str, method: &CastMethod, revealed: &str| {
        let setup = || {
            let mut t = board();
            let c = ripple(&mut t, card, method, revealed);
            (t, c)
        };
        castable(&setup, Zone::Library(P0))
    };
    // A split card has both names, whichever half was cast; an adventurer card and a modal
    // double-faced card only that of their front, which lets them be cast as either all the same.
    let half = CastMethod::Half;
    let ice = "Fire // Ice";
    assert_eq!(cast(ice, &half(0), ice), ["Fire 2", "Ice 2"]);
    assert_eq!(cast(ice, &half(1), ice), ["Fire 2", "Ice 2"]);
    let giant = "Bonecrusher Giant // Stomp";
    let either = ["Bonecrusher Giant 3", "Stomp 2"];
    assert_eq!(cast(giant, &front, giant), either);
    let valki = "Valki, God of Lies // Tibalt, Cosmic Impostor";
    let either = ["Valki, God of Lies 2", "Tibalt, Cosmic Impostor 7"];
    assert_eq!(cast(valki, &front, valki), either);
    // Their other face can be cast as a spell with its name.
    assert_eq!(cast(giant, &half(1), giant), ["Stomp 2"]);
    assert_eq!(cast(valki, &half(1), valki), ["Tibalt, Cosmic Impostor 7"]);
    // Another card isn't offered.
    assert_eq!(cast("Shock", &front, "Shock"), ["Shock 1"]);
    assert_eq!(cast("Shock", &front, giant), Vec::<String>::new());
    // Nor is one that can't be cast: "Your opponents can't cast spells from anywhere other than
    // their hands."
    for (there, want) in [
        (false, vec!["Cast Stomp without paying its mana cost?"]),
        (true, vec![]),
    ] {
        let mut t = TestGame::new(2);
        ripple(&mut t, giant, &half(1), giant);
        if there {
            t.battlefield(P1, "Drannith Magistrate");
        }
        assert_eq!(asks(&mut t), want);
    }
}

/// Twinning Glass: "You may cast a spell from your hand without paying its mana cost if it has
/// the same name as a spell that was cast this turn."
#[test]
fn a_spell_with_the_same_name_as_another() {
    cr!("601.3e", "709.3a", "709.3b", "716.3a", "716.3b", "201.2a");
    ruling!(
        "Fire // Ice",
        "If an effect allows you to cast a spell with certain characteristics, consider only the characteristics of the half you're casting."
    );
    for (card, half, name) in [
        ("Fire // Ice", CastMethod::Half(0), "Fire 2"),
        ("Fire // Ice", CastMethod::Half(1), "Ice 2"),
        (
            "Bonecrusher Giant // Stomp",
            CastMethod::Normal,
            "Bonecrusher Giant 3",
        ),
        ("Bonecrusher Giant // Stomp", CastMethod::Half(1), "Stomp 2"),
    ] {
        let glass = || {
            let mut t = board();
            let glass = t.battlefield(P0, "Twinning Glass");
            let first = t.hand(P0, card);
            mana(&mut t, 2);
            t.cast(P0, first).method(half.clone()).go();
            t.resolve_all();
            let second = t.hand(P0, card);
            t.activate(P0, glass, 0, &[]).unwrap();
            no_mana(&mut t);
            (t, second)
        };
        assert_eq!(castable(&glass, Zone::Hand(P0)), [name], "{card}");
    }
}

#[test]
fn a_spell_with_a_mana_value_from_among_several_cards() {
    cr!("601.3e", "709.3a", "719.3a", "702.102a", "702.127a", "608.2d");
    ruling!(
        "Primeval Spawn",
        "you may cast the back face of a modal double-faced card or either face of a split card as long as the spells you are casting together have a total mana value of 10 or less"
    );
    // Sunbird's Invocation: "You may cast a spell with mana value X or less from among cards
    // revealed this way", X being 4 here.
    let sunbird = |card: &str| {
        let mut t = board();
        t.battlefield(P0, "Sunbird's Invocation");
        t.g.players[0].library.clear();
        let c = t.library_top(P0, card);
        cast(&mut t, "Hill Giant");
        assert_eq!(t.stack_len(), 2, "Sunbird's Invocation triggered");
        (t, c)
    };
    each_card("Sunbird", &sunbird, &|_, mv| mv <= 4, Zone::Library(P0));
    // Kaho, Minamo Historian: "search your library for up to three instant cards, exile them";
    // "{X}, {T}: You may cast a spell with mana value X from among cards exiled with Kaho": a
    // half of a split card, never the card's combined mana value.
    for (card, spells) in &CARDS[..3] {
        if card.starts_with("Assault") {
            continue; // (No instant card.)
        }
        for x in 1..=4 {
            let kaho = || {
                let mut t = board();
                t.g.players[0].library.clear();
                let c = t.library_top(P0, card);
                let kaho = t.enter(P0, "Kaho, Minamo Historian");
                t.answer_choose(P0, &[c.into()]);
                t.resolve_all();
                assert_eq!(t.zone(c), Zone::Exile);
                t.g.obj_mut(kaho).summoning_sick = false;
                mana(&mut t, 1);
                t.answer(P0, DecisionKind::X, Answer::Number(x.into()));
                t.activate(P0, kaho, 0, &[]).unwrap();
                no_mana(&mut t);
                (t, c)
            };
            let want = those(spells, |(_, mv)| *mv == x);
            assert_eq!(castable(&kaho, Zone::Exile), want, "{card}, X = {x}");
        }
    }
    // Invoke Calamity: "up to two instant and/or sorcery spells with total mana value 6 or
    // less from your graveyard and/or hand": Ribbons from the graveyard, Wear // Tear fused
    // from the hand.
    for from in [Zone::Hand(P0), Zone::Graveyard(P0)] {
        for (card, spells) in CARDS {
            let invoke = || {
                let mut t = board();
                let c = match from {
                    Zone::Hand(_) => t.hand(P0, card),
                    _ => t.graveyard(P0, card),
                };
                cast(&mut t, "Invoke Calamity");
                (t, c)
            };
            let mut want = those(spells, |(n, mv)| {
                INSTANTS_AND_SORCERIES.contains(n) && *mv <= 6
            });
            match (*card, from) {
                ("Cut // Ribbons", Zone::Graveyard(_)) => want.push("Ribbons 2".into()),
                ("Wear // Tear", Zone::Hand(_)) => want.push("Wear // Tear 3".into()),
                _ => {}
            }
            assert_eq!(castable(&invoke, from), want, "{card}, {from:?}");
        }
    }
    // Primeval Spawn: "any number of spells with total mana value 10 or less from among them".
    // With a Room to cast after it, whose cheaper door is a spell with mana value 4, Blitz
    // Automaton can be cast only as a prototyped spell (3), and then either door (4 or 7).
    for (i, door) in ["Cramped Vents", "Access Maze"].into_iter().enumerate() {
        let mut t = board();
        t.g.players[0].library.clear();
        let room = t.library_top(P0, "Cramped Vents // Access Maze");
        let automaton = t.library_top(P0, "Blitz Automaton");
        let spawn = t.battlefield(P0, "Primeval Spawn");
        t.g.destroy(spawn, None);
        t.settle();
        assert_eq!(t.stack_len(), 1, "Primeval Spawn's ability triggered");
        let from = t.asked().len();
        t.answer_choose_moved(P0, &[automaton.into(), room.into()]);
        t.answer(P0, DecisionKind::Option, Answer::Index(i));
        t.g.resolve_top();
        let on_stack: Vec<_> =
            t.g.stack
                .iter()
                .map(|s| t.g.obj(*s).chars.name.to_string())
                .collect();
        assert_eq!(on_stack, ["Blitz Automaton", door]);
        assert_eq!(t.g.mana_value_of(t.g.stack[0]), 3);
        let options = questions(&t, from).into_iter();
        let options: Vec<String> = options.filter(|q| q.starts_with("Choose what")).collect();
        assert_eq!(options.len(), 1, "{options:?}");
        assert!(options[0].contains("Cramped Vents") && options[0].contains("Access Maze"));
    }
}

/// Spectral Arcanist: "When this creature enters, you may cast an instant or sorcery spell with
/// mana value less than or equal to the number of Spirits you control from a graveyard without
/// paying its mana cost": nothing is asked when there's no such spell.
#[test]
fn a_spell_with_a_mana_value_from_a_graveyard() {
    cr!("601.3e", "608.2d", "709.3a", "716.3a", "721.3a", "702.127a");
    for (card, spells) in CARDS {
        for spirits in 1..=4 {
            let arcanist = || {
                let mut t = board();
                for _ in 1..spirits {
                    t.battlefield(P0, "Will-o'-the-Wisp");
                }
                let c = t.graveyard(P0, card);
                t.enter(P0, "Spectral Arcanist");
                t.settle();
                assert_eq!(t.stack_len(), 1, "its ability triggered");
                (t, c)
            };
            let ok = |(n, mv): &(&str, u32)| INSTANTS_AND_SORCERIES.contains(n) && *mv <= spirits;
            let mut want = those(spells, ok);
            if card.starts_with("Cut") && spirits >= 2 {
                want.push("Ribbons 2".into());
            }
            let got = castable(&arcanist, Zone::Graveyard(P0));
            assert_eq!(got, want, "{card}, {spirits} Spirits");
        }
    }
}

/// "You may cast a spell with [a quality]" from among several cards is one question: which one,
/// if any.
#[test]
fn a_spell_or_none_is_one_question() {
    cr!("608.2c", "608.2d", "608.2g", "601.3e", "712.8c", "716.3a");
    // In Search of Greatness: "At the beginning of your upkeep, you may cast a permanent spell
    // from your hand with mana value equal to 1 plus the greatest mana value among other
    // permanents you control without paying its mana cost. If you don't, scry 1." With Llanowar
    // Elves that's 2: not Bonecrusher Giant (3), and Stomp (2) is no permanent spell.
    let valki = "Valki, God of Lies // Tibalt, Cosmic Impostor";
    let cosima = "Cosima, God of the Voyage // The Omenkeel";
    let giant = "Bonecrusher Giant // Stomp";
    let upkeep = |hand: &[&str], choose: Option<&str>| {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "In Search of Greatness");
        t.battlefield(P0, "Llanowar Elves");
        t.set_step(P0, Step::Untap);
        t.advance_to(P0, Step::Upkeep);
        t.settle();
        let cards: Vec<Entity> = hand.iter().map(|c| t.hand(P0, c).into()).collect();
        let chosen = hand.iter().zip(&cards).filter(|(c, _)| Some(**c) == choose);
        let chosen: Vec<Entity> = chosen.map(|(_, card)| *card).collect();
        t.answer_choose(P0, &chosen);
        let from = t.asked().len();
        t.g.resolve_top();
        let offered: Vec<(u32, u32, Vec<Entity>)> = t
            .asked()
            .split_off(from)
            .into_iter()
            .filter_map(|(_, d)| match d {
                Decision::ChooseEntities {
                    candidates,
                    min,
                    max,
                    ..
                } => Some((min, max, candidates)),
                _ => None,
            })
            .collect();
        let of = |v: &[usize]| v.iter().map(|&i| cards[i]).collect::<Vec<Entity>>();
        let scries = t.asked().split_off(from).into_iter();
        let scries = scries
            .filter(|(_, d)| matches!(d, Decision::Scry { .. }))
            .count();
        let questions = questions(&t, from).len();
        if questions > 0 {
            assert_eq!(offered, [(0, 1, of(&[0, 1]))], "{choose:?}");
        }
        (questions, top_spell(&t), scries)
    };
    let hand = [valki, cosima, giant, "Fire // Ice"];
    let omenkeel = Some("The Omenkeel 2".to_string());
    assert_eq!(upkeep(&hand, Some(cosima)), (1, omenkeel, 0));
    assert_eq!(upkeep(&hand, None), (1, None, 1));
    assert_eq!(upkeep(&[giant, "Fire // Ice"], None), (0, None, 1));
}

/// "You may cast it" for another cost, for more, for less or with mana of any type is offered only
/// if that can be paid, as the spells it can be paid for, and says what is paid.
#[test]
fn a_cast_for_another_cost_is_offered_if_it_can_be_paid() {
    cr!("608.2d", "601.2f", "601.2g", "601.2h", "601.3e", "118.9", "118.14", "716.3a");
    cr!("702.127a", "707.12");
    let yes_or_no = |t: &TestGame, from: usize| -> Vec<String> {
        let asked = t.asked().split_off(from).into_iter();
        let prompts = asked.filter_map(|(p, d)| match d {
            Decision::YesNo { prompt, .. } if p == P0 => Some(prompt),
            _ => None,
        });
        prompts.collect()
    };
    let nothing = Vec::<String>::new();
    // What P0 is asked as `attacker` attacks P1, with that many of the lands.
    let attacks = |mut t: TestGame, attacker: ObjectId, land: &str, lands: usize| {
        t.lands(P0, land, lands);
        t.set_step(P0, Step::BeginningOfCombat);
        let from = t.asked().len();
        t.attack(&[(attacker, P1.into())], &[]);
        t.resolve_all();
        yes_or_no(&t, from)
    };
    // Blue Mage's Cane: "exile up to one target instant or sorcery card from defending player's
    // graveyard. If you do, copy it. You may cast the copy by paying {3} rather than paying its
    // mana cost." Ribbons can't be cast from exile.
    let cane = |lands: usize| {
        let mut t = TestGame::new(2);
        let bears = t.battlefield(P0, "Grizzly Bears");
        let cane = t.battlefield(P0, "Blue Mage's Cane");
        t.g.attach(cane, bears.into());
        t.settle();
        let cut = t.graveyard(P1, "Cut // Ribbons");
        t.answer_targets(P0, &[cut.into()]);
        attacks(t, bears, "Island", lands)
    };
    let cut = "Cast Cut and pay {3} rather than pay its mana cost?";
    assert_eq!((cane(3), cane(2)), (vec![cut.into()], nothing.clone()));
    // Tinybones: "you may cast target nonland permanent card from that player's graveyard, and
    // mana of any type can be spent to cast that spell": {2}{R} for the Giant, {1}{R} for Stomp.
    let tinybones = |lands: usize| {
        let mut t = TestGame::new(2);
        let tinybones = t.battlefield(P0, "Tinybones, the Pickpocket");
        let giant = t.graveyard(P1, "Bonecrusher Giant // Stomp");
        t.answer_targets(P0, &[giant.into()]);
        attacks(t, tinybones, "Island", lands)
    };
    assert_eq!(tinybones(3), ["Cast Bonecrusher Giant?"]);
    assert_eq!(tinybones(2), ["Cast Stomp?"]);
    assert_eq!(tinybones(1), nothing);
    // Ogre Battlecaster: "by paying {R}{R} in addition to its other costs".
    let ogre = |lands: usize| {
        let mut t = TestGame::new(2);
        let ogre = t.battlefield(P0, "Ogre Battlecaster");
        let shock = t.graveyard(P0, "Shock");
        t.answer_targets(P0, &[shock.into()]);
        attacks(t, ogre, "Mountain", lands)
    };
    let shock = "Cast Shock and pay {R}{R} in addition to its other costs?";
    assert_eq!((ogre(3), ogre(2)), (vec![shock.into()], nothing.clone()));
    // God-Eternal Kefnet: "copy that card and you may cast the copy. That copy costs {2} less to
    // cast."
    let kefnet = |lands: usize| {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "God-Eternal Kefnet");
        t.library_top(P0, "Divination");
        t.lands(P0, "Island", lands);
        t.answer_yes(P0, true); // reveal it
        t.g.draw_cards(P0, 1);
        t.settle();
        let from = t.asked().len();
        t.resolve_all();
        yes_or_no(&t, from)
    };
    let divination = "Cast Divination for {2} less?";
    assert_eq!(
        (kefnet(1), kefnet(0)),
        (vec![divination.into()], nothing.clone())
    );
    // Amped Raptor: "you get {E}{E}. ... You may cast that card by paying an amount of {E} equal
    // to its mana value rather than paying its mana cost."
    let raptor = |energy: u32| {
        let mut t = TestGame::new(2);
        t.g.add_counters(P0.into(), "energy", energy, None);
        t.library_top(P0, "Bonecrusher Giant // Stomp");
        cast(&mut t, "Amped Raptor");
        let from = t.asked().len();
        t.resolve_all();
        yes_or_no(&t, from)
    };
    let stomp = "Cast Stomp and pay {E}{E} rather than pay its mana cost?";
    let giant = "Cast Bonecrusher Giant and pay an amount of {E} equal to its mana value rather \
                 than pay its mana cost?";
    assert_eq!(
        (raptor(0), raptor(1)),
        (vec![stomp.into()], vec![giant.into()])
    );
    // Wizard's Spellbook: "Copy that card. You may cast the copy." for {1}{U}. Whether to activate
    // mana abilities is a question only for a spell that must be cast if able: Wild Evocation's
    // ("reveals a card at random from their hand. ... the player casts it without paying its mana
    // cost if able"), under Thalia ("Noncreature spells cost {1} more to cast").
    let spellbook = |lands: usize| {
        let mut t = TestGame::new(2);
        let book = t.battlefield(P0, "Wizard's Spellbook");
        let anticipate = t.graveyard(P1, "Anticipate");
        t.lands(P0, "Island", lands);
        t.g.dice.loaded.extend([1]);
        t.set_step(P0, Step::PrecombatMain);
        t.activate(P0, book, 0, &[anticipate.into()]).unwrap();
        let from = t.asked().len();
        t.resolve_all();
        yes_or_no(&t, from)
    };
    assert_eq!(
        (spellbook(2), spellbook(1)),
        (vec!["Cast Anticipate?".into()], nothing)
    );
    // Nor for a spell chosen from among several, or none: Spectral Arcanist's ("you may cast an
    // instant or sorcery spell with mana value less than or equal to the number of Spirits you
    // control from a graveyard without paying its mana cost").
    let arcanist = |lands: usize| {
        let mut t = TestGame::new(2);
        t.battlefield(P1, "Thalia, Guardian of Thraben");
        t.lands(P0, "Island", lands);
        let opt = t.graveyard(P0, "Opt");
        let from = t.asked().len();
        t.answer_choose(P0, &[opt.into()]);
        t.enter(P0, "Spectral Arcanist");
        t.settle();
        t.resolve();
        (top_spell(&t), yes_or_no(&t, from))
    };
    assert_eq!(arcanist(1), (Some("Opt 1".to_string()), vec![]));
    assert_eq!(arcanist(0), (None, vec![]));
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Thalia, Guardian of Thraben");
    t.battlefield(P1, "Wild Evocation");
    t.lands(P0, "Island", 1);
    t.hand(P0, "Opt");
    t.advance_to(P1, Step::Upkeep);
    let from = t.asked().len();
    t.advance_to(P0, Step::Upkeep);
    t.resolve_all();
    let mana = "Activate mana abilities to pay for this spell?";
    assert_eq!(yes_or_no(&t, from), [mana]);
}

/// "..., and mana of any type can be spent to cast that spell" is about the spell cast then, not
/// about the card cast in some other way later in the turn.
#[test]
fn mana_of_any_type_is_only_for_the_spell_cast_this_way() {
    cr!("118.14", "608.2g", "702.34a");
    // Quistis Trepe: "When Quistis Trepe enters, you may cast target instant or sorcery card from a
    // graveyard, and mana of any type can be spent to cast that spell."
    let quistis = |cast_now: bool| {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        t.lands(P0, "Island", 1);
        let bolt = t.graveyard(P0, "Lightning Bolt");
        t.answer_targets(P0, &[bolt.into()]);
        t.answer_yes(P0, cast_now);
        t.enter(P0, "Quistis Trepe");
        t.settle();
        t.resolve();
        (t, bolt)
    };
    let (t, _) = quistis(true);
    assert_eq!(top_spell(&t).as_deref(), Some("Lightning Bolt 1"));
    let (mut t, bolt) = quistis(false);
    assert_eq!(top_spell(&t), None);
    // Snapcaster Mage: "When Snapcaster Mage enters, target instant or sorcery card in your
    // graveyard gains flashback until end of turn. The flashback cost is equal to its mana cost."
    t.answer_targets(P0, &[bolt.into()]);
    t.enter(P0, "Snapcaster Mage");
    t.settle();
    t.resolve_all();
    let flashback = CastMethod::Keyword(KeywordKind::Flashback);
    let cast = t
        .cast(P0, bolt)
        .method(flashback.clone())
        .target(P1)
        .try_go();
    assert!(cast.is_err());
    t.lands(P0, "Mountain", 1);
    t.cast(P0, bolt).method(flashback).target(P1).go();
}

/// "You may cast the other cards", "you may cast up to one target instant card and/or up to one
/// target sorcery card": each of them or not, and only those that can be cast are asked about.
#[test]
fn each_of_several_cards_may_be_cast_or_not() {
    cr!("608.2g", "608.2d", "601.2c");
    ruling!(
        "Emergent Ultimatum",
        "If you wish to cast any exiled cards, you do so as part of the resolution of Emergent Ultimatum."
    );
    ruling!(
        "Finale of Promise",
        "first you cast the target instant card and/or the target sorcery card in either order"
    );
    // What P0 is asked, answering as `answers` say, and the spells then on the stack.
    let run = |setup: &dyn Fn() -> TestGame, answers: [bool; 2]| {
        let mut t = setup();
        let from = t.asked().len();
        for yes in answers {
            t.answer_yes(P0, yes);
        }
        t.g.resolve_top();
        let mut asked = questions(&t, from);
        asked.retain(|q| q.starts_with("Cast "));
        let name = |s: &ObjectId| t.g.obj(*s).chars.name.to_string();
        (asked, t.g.stack.iter().map(name).collect::<Vec<_>>())
    };
    let ultimatum = |third: &'static str| {
        move || {
            let mut t = TestGame::new(2);
            t.g.players[0].library.clear();
            let cards = ["Grizzly Bears", "Elvish Mystic", third].map(|c| t.library_top(P0, c));
            // P1 chooses the first; it's shuffled into the library.
            t.answer_choose(P0, &cards.map(Entity::Object));
            t.answer_choose_moved(P1, &[cards[0].into()]);
            cast(&mut t, "Emergent Ultimatum");
            t
        }
    };
    let finale = |instant: &'static str| {
        move || {
            let mut t = TestGame::new(2);
            let cards = [instant, "Divination"].map(|c| t.graveyard(P0, c));
            let s = t.hand(P0, "Finale of Promise");
            mana(&mut t, 6);
            let c = t.cast(P0, s).x(3);
            c.target(cards[0]).target(cards[1]).go();
            no_mana(&mut t);
            t
        }
    };
    let both: [(&dyn Fn() -> TestGame, [&str; 2]); 2] = [
        (&ultimatum("Divination"), ["Elvish Mystic", "Divination"]),
        (&finale("Lightning Bolt"), ["Lightning Bolt", "Divination"]),
    ];
    for (setup, cards) in both {
        for answers in [[true, true], [true, false], [false, true], [false, false]] {
            let (asked, spells) = run(setup, answers);
            assert_eq!(
                asked,
                cards.map(|c| format!("Cast {c} without paying its mana cost?"))
            );
            let want = cards.into_iter().zip(answers).filter(|(_, yes)| *yes);
            assert_eq!(spells, want.map(|(c, _)| c).collect::<Vec<_>>());
        }
    }
    // Nothing for Naturalize to target: it's the other card alone.
    let one: [(&dyn Fn() -> TestGame, &str); 2] = [
        (&ultimatum("Naturalize"), "Elvish Mystic"),
        (&finale("Naturalize"), "Divination"),
    ];
    for (setup, card) in one {
        let (asked, spells) = run(setup, [true, true]);
        assert_eq!(
            asked,
            [format!("Cast {card} without paying its mana cost?")]
        );
        assert_eq!(spells, [card]);
    }
}

// --- An amount taken from the spell -----------------------------------------------------------

#[test]
fn what_a_spell_costs_is_taken_from_the_spell_its_cast_as() {
    cr!("601.3e", "118.9", "119.4", "107.14", "709.3a", "716.3a", "712.8c", "719.3a");
    ruling!(
        "Blitz Automaton",
        "Its color and mana value are determined by that mana cost."
    );
    // Bismuth Mindrender: "You may cast that card by paying life equal to the spell's mana
    // value rather than paying its mana cost." A player can't pay more life than they have.
    for life in [20, 2] {
        let bismuth = |card: &str| {
            let mut t = board();
            let b = t.battlefield(P0, "Bismuth Mindrender");
            let c = t.library_top(P1, card);
            t.library_top(P1, "Forest");
            t.g.player_mut(P0).life = life;
            t.set_step(P0, Step::CombatDamage);
            t.g.deal_damage(b, P1.into(), 4, true);
            t.settle();
            assert_eq!(t.stack_len(), 1, "Bismuth's ability triggered");
            (t, c)
        };
        for (card, spells) in CARDS {
            let paid = |t: &TestGame, mv: u32| assert_eq!(t.life(P0), life - mv as i32, "{card}");
            let got = castable_and(&|| bismuth(card), Zone::Exile, &paid);
            let want = those(spells, |(_, mv)| *mv as i32 <= life);
            assert_eq!(got, want, "{card}, {life} life");
        }
    }
    // Amped Raptor: "you get {E}{E}. Then ... You may cast that card by paying an amount of
    // {E} equal to its mana value rather than paying its mana cost." (So Matt Tabak of Wizards on
    // Wear // Tear, Sept 24, 2026,
    // https://bsky.app/profile/wotcmatt.bsky.social/post/3mwbqf6r7622n.)
    for more in [0, 5] {
        let raptor = |card: &str| {
            let mut t = board();
            t.g.add_counters(P0.into(), "energy", more, None);
            let c = t.library_top(P0, card);
            t.library_top(P0, "Forest");
            cast(&mut t, "Amped Raptor");
            t.g.resolve_top();
            t.settle();
            assert_eq!(t.stack_len(), 1, "Amped Raptor's ability triggered");
            (t, c)
        };
        for (card, spells) in CARDS {
            let paid = |t: &TestGame, mv: u32| {
                assert_eq!(t.g.player(P0).counter("energy"), more + 2 - mv, "{card}")
            };
            let got = castable_and(&|| raptor(card), Zone::Exile, &paid);
            let want = those(spells, |(_, mv)| *mv <= more + 2);
            assert_eq!(got, want, "{card}, {} energy", more + 2);
        }
    }
    // Anrakyr the Traveller: "you may cast an artifact spell from your hand or graveyard by
    // paying life equal to its mana value rather than paying its mana cost": the artifact
    // creature either way, the artifact on the back of Cosima.
    for buried in [false, true] {
        for (card, spells) in CARDS {
            let anrakyr = || {
                let mut t = board();
                let a = t.battlefield(P0, "Anrakyr the Traveller");
                let c = match buried {
                    true => t.graveyard(P0, card),
                    false => t.hand(P0, card),
                };
                t.answer(
                    P0,
                    DecisionKind::Attackers,
                    Answer::Attackers(vec![(a, P1.into())]),
                );
                t.set_step(P0, Step::BeginningOfCombat);
                t.advance_to(P0, Step::DeclareAttackers);
                t.settle();
                assert_eq!(t.stack_len(), 1, "Anrakyr's ability triggered");
                (t, c)
            };
            let rest = match buried {
                true => Zone::Graveyard(P0),
                false => Zone::Hand(P0),
            };
            let paid = |t: &TestGame, mv: u32| assert_eq!(t.life(P0), 20 - mv as i32, "{card}");
            let artifact = |(n, _): &(&str, u32)| ["Blitz Automaton", "The Omenkeel"].contains(n);
            let got = castable_and(&anrakyr, rest, &paid);
            assert_eq!(got, those(spells, artifact), "{card}");
        }
    }
}

/// Casting a card face down with morph or disguise is for an alternative cost ({3}): possible
/// while an effect lets its player cast it for its costs, but not for the cost an effect gives
/// it, or for none.
#[test]
fn a_card_cast_for_its_costs_can_be_cast_face_down() {
    cr!("702.37c", "702.168b", "118.9", "118.9a", "608.2g", "708.4", "601.3e");
    ruling!(
        "Chandra, Torch of Defiance",
        "You may pay alternative costs such as emerge rather than the card's mana cost."
    );
    ruling!(
        "Branch of Vitu-Ghazi",
        "put it on the stack face down so no other player knows what it is, and pay {3} to cast it. This is an alternative cost."
    );
    // "Exile the top card of your library. You may cast that card." The face-down spell has no
    // name and no mana cost; it isn't a land, so a land card can be cast as that alone.
    let face_down = " 0";
    let exile = |who: &str, card: &str| {
        let mut t = TestGame::new(2);
        let c = t.library_top(P0, card);
        let who = t.battlefield(P0, who);
        t.lands(P0, "Plains", 7);
        t.activate(P0, who, 0, &[]).unwrap();
        (t, c)
    };
    for (card, want) in [
        ("Exalted Angel", vec!["Exalted Angel 6", face_down]),
        ("Zoetic Cavern", vec![face_down]),
        ("Branch of Vitu-Ghazi", vec![face_down]),
        ("Forest", vec![]),
        ("Hill Giant", vec!["Hill Giant 4"]),
    ] {
        // (Hill Giant's red mana from a Mountain.)
        let chandra = || {
            let (mut t, c) = exile("Chandra, Torch of Defiance", card);
            t.lands(P0, "Mountain", 1);
            (t, c)
        };
        assert_eq!(castable(&chandra, Zone::Exile), want, "{card}");
    }
    let (mut t, _) = exile("Chandra, Torch of Defiance", "Zoetic Cavern");
    let from = t.asked().len();
    t.answer_yes(P0, true);
    t.g.resolve_top();
    assert_eq!(questions(&t, from), ["Cast Zoetic Cavern (face down)?"]);
    let tapped = t.g.permanents().filter(|o| o.tapped).count();
    assert_eq!(tapped, 3, "{{3}} was paid");
    // Without paying its mana cost: only face up.
    let angel = castable(&|| solstice(7, "Exalted Angel"), Zone::Hand(P0));
    assert_eq!(angel, ["Exalted Angel 6"]);
}

// --- Permissions that last --------------------------------------------------------------------

/// The spells P0 can begin to cast `card` as now, having seven mana of each color.
fn may_cast(t: &mut TestGame, card: ObjectId) -> Vec<String> {
    mana(t, 7);
    let card = t.g.current(card);
    let options = t.g.cast_options(P0, card);
    let now = options.iter().filter(|o| t.g.can_begin_cast(P0, card, o));
    let spell = |o| {
        let c = t.g.option_characteristics(card, o);
        let mv = c.mana_cost.as_ref().map_or(0, |m| m.mana_value());
        format!("{} {mv}", c.name)
    };
    let mut spells: Vec<String> = now.map(spell).collect();
    spells.dedup();
    spells
}

/// "Until your next turn, you may cast it if it's an instant or sorcery spell", "For as long as
/// it remains exiled, you may cast it if it's a creature spell", "you may cast a permanent spell
/// with mana value 2 or less from your graveyard".
#[test]
fn a_permission_for_a_card_that_is_such_a_spell() {
    cr!("601.3e", "601.3f", "406.3b", "716.3a", "719.3a", "712.8c", "118.6", "702.37c", "702.168b");
    ruling!(
        "Giant Killer // Chop Down",
        "if Giant Killer is exiled with the last ability of Vivien, Champion of the Wilds, you can't cast it as Chop Down"
    );
    // (Ancestral Vision has no mana cost to pay.)
    let payable = |name: &str| name != "Ancestral Vision";
    for (card, spells) in CARDS {
        let mut t = board();
        let c = t.library_top(P0, card);
        let nivix = t.battlefield(P0, "Nivix, Aerie of the Firemind");
        mana(&mut t, 2);
        t.activate(P0, nivix, 1, &[]).unwrap();
        t.g.resolve_top();
        let want = those(spells, |(name, _)| {
            INSTANTS_AND_SORCERIES.contains(name) && payable(name)
        });
        assert_eq!(may_cast(&mut t, c), want, "Nivix: {card}");

        let mut t = board();
        t.g.players[0].library.clear();
        let c = t.library_top(P0, card);
        let vivien = t.battlefield(P0, "Vivien, Champion of the Wilds");
        t.activate(P0, vivien, 1, &[]).unwrap();
        t.g.resolve_top();
        let creature = |(name, _): &(&str, u32)| {
            !INSTANTS_AND_SORCERIES.contains(name)
                && ![
                    "Cramped Vents",
                    "Access Maze",
                    "Tibalt, Cosmic Impostor",
                    "The Omenkeel",
                ]
                .contains(name)
        };
        assert_eq!(
            may_cast(&mut t, c),
            those(spells, creature),
            "Vivien: {card}"
        );

        let mut t = board();
        t.battlefield(P0, "Lurrus of the Dream-Den");
        let c = t.graveyard(P0, card);
        let mut want = those(spells, |(name, mv)| {
            !INSTANTS_AND_SORCERIES.contains(name) && *mv <= 2
        });
        // (By its own aftermath.)
        if *card == "Cut // Ribbons" {
            want.push("Ribbons 2".into());
        }
        assert_eq!(may_cast(&mut t, c), want, "Lurrus: {card}");
    }
    // Face down it's a creature spell with mana value 0, a land card with disguise or morph too
    // (so Matt Tabak of Wizards, Feb 3, 2025,
    // https://bsky.app/profile/wotcmatt.bsky.social/post/3lhcajlwl4c2j).
    for (card, want) in [
        ("Branch of Vitu-Ghazi", &[" 0"][..]),
        ("Exalted Angel", &[" 0"]),
        ("Forest", &[]),
    ] {
        let mut t = board();
        t.battlefield(P0, "Lurrus of the Dream-Den");
        let c = t.graveyard(P0, card);
        assert_eq!(may_cast(&mut t, c), want, "Lurrus: {card}");
    }
}

/// A land card exiled this way can be cast as its Adventure, an instant.
#[test]
fn a_land_cards_adventure_can_be_cast_with_a_permission_to_cast_the_card() {
    cr!("716.3", "716.3a", "305.9", "601.3e");
    ruling!(
        "Lindblum, Industrial Regency // Mage Siege",
        "use only its alternative characteristics to determine whether it's legal to cast that spell"
    );
    const LINDBLUM: &str = "Lindblum, Industrial Regency // Mage Siege";
    let siege = ["Mage Siege 3"];
    // "Whenever [it] deals combat damage to a player, exile the top card of that player's
    // library. You may cast that card for as long as it remains exiled."
    for who in ["Ramirez DePietro, Pillager", "The Magic Bandit"] {
        for (card, want) in [(LINDBLUM, &siege[..]), ("Forest", &[])] {
            let mut t = board();
            let attacker = t.battlefield(P0, who);
            let c = t.library_top(P1, card);
            t.set_step(P0, Step::CombatDamage);
            t.g.deal_damage(attacker, P1.into(), 3, true);
            t.settle();
            t.g.resolve_top();
            assert_eq!(t.zone(c), Zone::Exile);
            assert_eq!(may_cast(&mut t, c), want, "{who}: {card}");
        }
    }
    // Hurl Through Hell: "Exile target creature. Until the end of your next turn, you may cast
    // that card": a land that was animated.
    let mut t = board();
    let c = t.battlefield(P1, LINDBLUM);
    let animate = t.hand(P0, "Natural Affinity");
    let hurl = t.hand(P0, "Hurl Through Hell");
    mana(&mut t, 7);
    t.cast(P0, animate).go();
    t.resolve();
    t.cast(P0, hurl).target(c).go();
    t.resolve();
    assert_eq!(t.zone(c), Zone::Exile);
    assert_eq!(may_cast(&mut t, c), siege);
    // Kheru Spellsnatcher: "counter target spell. If that spell is countered this way, exile it
    // ... You may cast that card without paying its mana cost for as long as it remains
    // exiled": a land card again once it's exiled.
    let mut t = board();
    let snatcher = t.hand(P0, "Kheru Spellsnatcher");
    mana(&mut t, 7);
    t.cast(P0, snatcher)
        .method(CastMethod::FaceDown(KeywordKind::Morph))
        .go();
    t.resolve_all();
    let c = t.hand(P1, LINDBLUM);
    t.lands(P1, "Mountain", 3);
    let spell = t.cast(P1, c).method(CastMethod::Half(1)).go();
    assert_eq!(top_spell(&t).as_deref(), Some("Mage Siege 3"));
    t.answer_targets(P0, &[spell.into()]);
    let obj = t.g.current(snatcher);
    let turn_up = Action::Special(SpecialAction::TurnFaceUp { obj });
    t.g.turn.priority = Some(P0);
    t.g.perform_action(P0, turn_up).unwrap();
    t.settle();
    t.g.resolve_top();
    assert_eq!(t.zone(c), Zone::Exile);
    assert_eq!(may_cast(&mut t, c), siege);
}

/// "Each instant and sorcery card in your graveyard that's exactly two colors has jump-start",
/// "nonland permanent cards in your graveyard have retrace": a card is cast that way as each
/// spell that would have the quality. So Jess Dunks of Wizards on Niv-Mizzet, Supreme with the
/// first two cards (Feb 4, 2026,
/// https://bsky.app/profile/wotcjess.bsky.social/post/3me2xmhckxs2i) and on Six with an
/// Adventure or an Omen (April 12, 2026, .../post/3mjcy4r3zis2b).
#[test]
fn a_keyword_that_cards_with_a_quality_have_is_asked_of_each_spell() {
    cr!("601.3e", "709.3a", "712.8c", "716.3a", "721.3a", "702.133a", "702.81a");
    let of = |who: &str, card: &str, want: &[&str]| {
        let mut t = board();
        t.battlefield(P0, who);
        // (To discard for jump-start or retrace.)
        t.hand(P0, "Forest");
        let c = t.graveyard(P0, card);
        assert_eq!(may_cast(&mut t, c), want, "{who}: {card}");
    };
    // A card of three colors, each half of two; one of two colors, each half of one.
    let niv = "Niv-Mizzet, Supreme";
    of(niv, "Fuss // Bother", &["Fuss 3", "Bother 6"]);
    of(niv, "Fire // Ice", &[]);
    of(niv, "Terminate", &["Terminate 2"]);
    of(
        "Six",
        "Bonecrusher Giant // Stomp",
        &["Bonecrusher Giant 3"],
    );
    of(
        "Six",
        "Whirlwing Stormbrood // Dynamic Soar",
        &["Whirlwing Stormbrood 5"],
    );
    of(
        "Six",
        "Valki, God of Lies // Tibalt, Cosmic Impostor",
        &["Valki, God of Lies 2", "Tibalt, Cosmic Impostor 7"],
    );
    of(
        "Six",
        "Shatterskull Smashing // Shatterskull, the Hammer Pass",
        &[],
    );
}

/// What an effect says of the cards a spell is chosen among is asked of each card as it is where
/// it is, and there a land card with an Adventure is a land card (CR 716.4): it isn't among "the
/// nonland cards exiled this way" (so Matt Tabak of Wizards on Etali, June 6, 2025,
/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lqvq6xc2kc2u), nor the card at which
/// cascade, discover and the like stop (May 11, 2025, .../post/3lownahasjc25). It's among "the
/// other cards exiled this way".
#[test]
fn a_land_card_with_an_adventure_is_no_nonland_card() {
    cr!("716.4", "601.3e", "701.57a", "702.85a");
    ruling!(
        "Lindblum, Industrial Regency // Mage Siege",
        "An adventurer card uses only its non-Adventure characteristics in every zone except the stack"
    );
    const LINDBLUM: &str = "Lindblum, Industrial Regency // Mage Siege";
    // On top of each library: Lindblum, a land with morph, and then a creature card.
    let libraries = |t: &mut TestGame| {
        [(P0, "Grizzly Bears"), (P1, "Hill Giant")].map(|(p, creature)| {
            let creature = t.library_top(p, creature);
            t.library_top(p, "Zoetic Cavern");
            (t.library_top(p, LINDBLUM), creature)
        })
    };
    // The cards `p` was offered in a choice since the log of questions was `from` long.
    let offered = |t: &TestGame, p: PlayerId, from: usize| -> Vec<String> {
        let asked = t.asked().split_off(from).into_iter();
        let cards = asked.filter_map(|(q, d)| match d {
            Decision::ChooseEntities { candidates, .. } if q == p => Some(candidates),
            _ => None,
        });
        let name = |e: Entity| match e {
            Entity::Object(o) => t.g.obj(o).chars.name.to_string(),
            e => format!("{e:?}"),
        };
        let mut names: Vec<String> = cards.flatten().map(name).collect();
        names.sort();
        names
    };
    // The same words after an effect that exiles any cards.
    let made_up = |t: &mut TestGame, cards: &str| {
        let text = format!(
            "Exile the top three cards of your library. You may cast any number of spells from \
             among {cards} exiled this way without paying their mana costs."
        );
        let def = card_from_text("Made Up", "{R}", "Sorcery", None, &text);
        let s = t.custom(P0, def, Zone::Hand(P0));
        mana(t, 1);
        t.cast(P0, s).go();
        no_mana(t);
    };
    let lands = "Lindblum, Industrial Regency";
    // "You may cast any number of spells from among the nonland cards exiled this way."
    let begin: [(&str, &dyn Fn(&mut TestGame), &[&str]); 4] = [
        (
            "Etali, Primal Conqueror // Etali, Primal Sickness",
            &|t| {
                t.enter(P0, "Etali, Primal Conqueror // Etali, Primal Sickness");
            },
            &["Grizzly Bears", "Hill Giant"],
        ),
        // "... from among those nonland cards" of each opponent.
        (
            "Fevered Suspicion",
            &|t| cast(t, "Fevered Suspicion"),
            &["Hill Giant"],
        ),
        (
            "nonland cards",
            &|t| made_up(t, "the nonland cards"),
            &["Grizzly Bears"],
        ),
        (
            "cards",
            &|t| made_up(t, "the cards"),
            &["Grizzly Bears", lands],
        ),
    ];
    for (who, begin, want) in begin {
        let mut t = board();
        libraries(&mut t);
        begin(&mut t);
        t.settle();
        let from = t.asked().len();
        t.g.resolve_top();
        assert!(t.in_exile(lands), "{who}");
        assert_eq!(offered(&t, P0, from), want, "{who}");
    }
    // Plargg and Nassari: "An opponent chooses a nonland card exiled this way. You may cast up to
    // two spells from among the other cards exiled this way".
    let mut t = board();
    t.battlefield(P0, "Plargg and Nassari");
    t.advance_to(P1, Step::End);
    let [(lindblum, _), (_, giant)] = libraries(&mut t);
    t.answer_choose_moved(P1, &[giant.into()]);
    t.answer_choose_moved(P0, &[lindblum.into()]);
    let from = t.asked().len();
    t.advance_to(P0, Step::Upkeep);
    t.settle();
    t.g.resolve_top();
    assert_eq!(offered(&t, P1, from), ["Grizzly Bears", "Hill Giant"]);
    assert_eq!(offered(&t, P0, from), ["Grizzly Bears", lands, lands]);
    assert_eq!(top_spell(&t).as_deref(), Some("Mage Siege 3"));
    // "Exile cards from the top of your library until you exile a nonland card": the creature
    // card, though Mage Siege would qualify too.
    let begin: [(&str, &dyn Fn(&mut TestGame)); 3] = [
        ("Solstice Revelations", &|t| {
            t.lands(P0, "Mountain", 4);
            cast(t, "Solstice Revelations");
        }),
        ("Bloodbraid Elf", &|t| cast(t, "Bloodbraid Elf")),
        ("Trumpeting Carnosaur", &|t| {
            t.enter(P0, "Trumpeting Carnosaur");
        }),
    ];
    for (who, begin) in begin {
        let mut t = board();
        libraries(&mut t);
        begin(&mut t);
        t.settle();
        let from = t.asked().len();
        t.answer_yes(P0, true);
        t.g.resolve_top();
        assert_eq!(questions(&t, from).len(), 1, "{who}");
        assert_eq!(top_spell(&t).as_deref(), Some("Grizzly Bears 2"), "{who}");
    }
}

/// Casts the card of `setup` in each way P0 could begin to cast it now, each in a game of its
/// own; `paid` looks at the game after each, given the spell's mana value.
fn cast_each_way(
    setup: &dyn Fn() -> (TestGame, ObjectId),
    paid: &dyn Fn(&TestGame, u32),
) -> Vec<String> {
    let mut spells: Vec<String> = Vec::new();
    loop {
        let (mut t, card) = setup();
        let card = t.g.current(card);
        let options = t.g.cast_options(P0, card);
        let mut now = (0..options.len()).filter(|i| t.g.can_begin_cast(P0, card, &options[*i]));
        let Some(i) = now.nth(spells.len()) else {
            return spells;
        };
        let method = &options[i].method;
        let k = options[..i].iter().filter(|o| o.method == *method).count();
        t.answer(P0, DecisionKind::Option, Answer::Index(k));
        let spell = t.cast(P0, card).method(method.clone()).go();
        spells.push(top_spell(&t).expect("a spell"));
        paid(&t, t.g.mana_value_of(spell));
    }
}

/// "If you cast a spell this way, pay life equal to that spell's mana value rather than pay its
/// mana cost", "by waterbending {X} rather than paying its mana cost, where X is its mana
/// value".
#[test]
fn a_permission_for_a_cost_taken_from_the_spell() {
    cr!("601.3e", "118.9", "118.9c", "601.2f", "709.3a", "716.3a", "712.8c", "719.3a", "107.3b");
    ruling!(
        "Blitz Automaton",
        "Its color and mana value are determined by that mana cost."
    );
    for (card, spells) in CARDS {
        // Xander's Pact.
        let pact = || {
            let mut t = board();
            let c = t.library_top(P1, card);
            cast(&mut t, "Xander's Pact");
            t.g.resolve_top();
            assert_eq!(t.zone(c), Zone::Exile);
            (t, c)
        };
        let life = |t: &TestGame, mv: u32| assert_eq!(t.life(P0), 20 - mv as i32, "{card}");
        assert_eq!(
            cast_each_way(&pact, &life),
            those(spells, |_| true),
            "{card}"
        );
        // Hama, the Bloodbender: "Exile up to one noncreature, nonland card".
        let hama = || {
            let mut t = board();
            t.set_step(P0, Step::PrecombatMain);
            let c = t.graveyard(P1, card);
            t.answer_targets(P0, &[P1.into()]);
            t.answer_choose(P0, &[c.into()]);
            t.enter(P0, "Hama, the Bloodbender");
            t.resolve_all();
            mana(&mut t, 2);
            (t, c)
        };
        let waterbent = |t: &TestGame, mv: u32| {
            assert_eq!(t.g.player(P0).mana_pool.total(), 10 - mv as usize, "{card}")
        };
        let creature = |(n, _): &(&str, u32)| {
            !INSTANTS_AND_SORCERIES.contains(n) && !["Cramped Vents", "Access Maze"].contains(n)
        };
        let want = those(spells, |_| !creature(&spells[0]));
        assert_eq!(cast_each_way(&hama, &waterbent), want, "Hama: {card}");
    }
}

/// "You may cast a spell from your hand by paying life equal to its mana value rather than paying
/// its mana cost" and the like, as a rule for the spells a player casts.
#[test]
fn a_rule_for_a_cost_taken_from_the_spell() {
    cr!("601.3e", "118.9", "118.9c", "601.2f", "702.102a", "709.3a", "712.8c", "716.3a", "719.3a");
    // How each card's rule is set up, and where the card it's used for is.
    let access_maze = |card: &str| {
        let mut t = board();
        let room = t.battlefield(P0, "Cramped Vents // Access Maze");
        mtg_engine::rooms::unlock(&mut t.g, room, 1, P0);
        t.set_step(P0, Step::PrecombatMain);
        let c = t.hand(P0, card);
        (t, c)
    };
    // "Once during each of your turns, you may cast an enchantment spell by paying life ..."
    let demon = |card: &str| {
        let mut t = board();
        t.battlefield(P0, "Demon of Fate's Design");
        t.set_step(P0, Step::PrecombatMain);
        let c = t.hand(P0, card);
        (t, c)
    };
    // "Rather than pay the mana cost of the next spell you cast this turn, you may pay life ..."
    let bloodcaster = |card: &str| {
        let mut t = board();
        let b = t.battlefield(P0, "Marshland Bloodcaster");
        t.set_step(P0, Step::PrecombatMain);
        mana(&mut t, 2);
        t.activate(P0, b, 0, &[]).unwrap();
        t.g.resolve_top();
        no_mana(&mut t);
        let c = t.hand(P0, card);
        (t, c)
    };
    // "You may play lands and cast spells from the top of your library. If you cast a spell this
    // way, pay life ..."
    let citadel = |card: &str| {
        let mut t = board();
        t.battlefield(P0, "Bolas's Citadel");
        t.set_step(P0, Step::PrecombatMain);
        let c = t.library_top(P0, card);
        (t, c)
    };
    type Setup<'a> = &'a dyn Fn(&str) -> (TestGame, ObjectId);
    let enchantment = |name: &str| ["Cramped Vents", "Access Maze"].contains(&name);
    let rules: [(&str, Setup, bool, bool); 4] = [
        ("Access Maze", &access_maze, false, true),
        ("Demon of Fate's Design", &demon, true, true),
        ("Marshland Bloodcaster", &bloodcaster, false, true),
        ("Bolas's Citadel", &citadel, false, false),
    ];
    for (rule, setup, enchantments, from_hand) in rules {
        for (card, spells) in CARDS {
            let life =
                |t: &TestGame, mv: u32| assert_eq!(t.life(P0), 20 - mv as i32, "{rule}: {card}");
            let mut want = those(spells, |(n, _)| !enchantments || enchantment(n));
            // (Both halves, from the hand.)
            if card.starts_with("Wear") && from_hand && !enchantments {
                want.push("Wear // Tear 3".into());
            }
            let got = cast_each_way(&|| setup(card), &life);
            assert_eq!(got, want, "{rule}: {card}");
        }
    }
}

// --- Continuous effects on the spell ----------------------------------------------------------

/// "Any continuous effects that would apply to that object once it had those characteristics"
/// count (CR 601.3e).
#[test]
fn continuous_effects_on_the_spell_count() {
    cr!("601.3e", "110.4a");
    // Encroaching Mycosynth: "Nonland permanents you control are artifacts in addition to their
    // other types. The same is true for permanent spells you control and nonland permanent
    // cards you own that aren't on the battlefield." Anrakyr casts "an artifact spell from your
    // hand or graveyard": Bonecrusher Giant is one, its Adventure isn't.
    for mycosynth in [false, true] {
        let anrakyr = || {
            let mut t = board();
            let a = t.battlefield(P0, "Anrakyr the Traveller");
            if mycosynth {
                t.battlefield(P0, "Encroaching Mycosynth");
            }
            let c = t.hand(P0, "Bonecrusher Giant // Stomp");
            t.answer(
                P0,
                DecisionKind::Attackers,
                Answer::Attackers(vec![(a, P1.into())]),
            );
            t.set_step(P0, Step::BeginningOfCombat);
            t.advance_to(P0, Step::DeclareAttackers);
            t.settle();
            (t, c)
        };
        let want: &[&str] = match mycosynth {
            true => &["Bonecrusher Giant 3"],
            false => &[],
        };
        assert_eq!(castable(&anrakyr, Zone::Hand(P0)), want);
    }
    // Maskwood Nexus: "Creatures you control are every creature type. The same is true for
    // creature spells you control and creature cards you own that aren't on the battlefield."
    // West Coast Expansion: "Draw X cards. If X is 5 or more, you may cast a Hero spell from
    // your hand without paying its mana cost."
    // (Bonecrusher Giant's Adventure isn't a creature spell; both faces of Norman Osborn are.)
    let cards: [(&str, &[&str]); 2] = [
        ("Bonecrusher Giant // Stomp", &["Bonecrusher Giant 3"]),
        (
            "Norman Osborn // Green Goblin",
            &["Norman Osborn 2", "Green Goblin 4"],
        ),
    ];
    for (card, heroes) in cards {
        for nexus in [false, true] {
            let expansion = || {
                let mut t = board();
                if nexus {
                    t.battlefield(P0, "Maskwood Nexus");
                }
                for _ in 0..5 {
                    t.library_top(P0, "Forest");
                }
                let c = t.hand(P0, card);
                let s = t.hand(P0, "West Coast Expansion");
                mana(&mut t, 7);
                t.cast(P0, s).x(5).go();
                no_mana(&mut t);
                (t, c)
            };
            let want: &[&str] = if nexus { heroes } else { &[] };
            assert_eq!(castable(&expansion, Zone::Hand(P0)), want, "{card}");
        }
    }
}

/// The quality an effect asks of a spell cast as it resolves is asked, as any permission's is,
/// of the card where it is, as the player begins to cast it, and of the spell it becomes once
/// it has moved to the stack (CR 601.2a, 601.2e, 601.3). Ashes of the Fallen: "Each creature card
/// in your graveyard has the chosen creature type in addition to its other types." (Arcane
/// Adaptation says "the same is true for creature spells you control".) Tarmogoyf in a graveyard
/// counts itself. And a card that Yixlid Jailer ("Cards in graveyards lose all abilities.") takes
/// the abilities of there has them as a spell. No printed card asks for a type or a power, or can
/// be prototyped, where it's cast from a graveyard as an effect resolves: made-up sorceries.
#[test]
fn a_quality_the_card_has_only_in_the_graveyard_or_only_as_a_spell() {
    cr!("601.2a", "601.2e", "601.3", "601.3e", "601.6", "118.9", "702.160a", "719.2a", "719.3");
    interp!("permission-judges-defined-power-on-the-stack");
    ruling!(
        "Yixlid Jailer",
        "That spell's additional and alternative costs may be applied."
    );
    type Case = (
        &'static str,
        &'static str,
        &'static [&'static str],
        Option<&'static str>,
        &'static [&'static str],
    );
    let cases: [Case; 7] = [
        ("a Zombie spell", "Hill Giant", &[], None, &[]),
        (
            "a Zombie spell",
            "Hill Giant",
            &["Ashes of the Fallen"],
            None,
            &[],
        ),
        (
            "a Zombie spell",
            "Hill Giant",
            &["Arcane Adaptation"],
            None,
            &["Hill Giant 4"],
        ),
        // (1/2 there and a 0/1 spell; with a land card there, 2/3 and 1/2.)
        (
            "a creature spell with power 1 or less",
            "Tarmogoyf",
            &[],
            None,
            &["Tarmogoyf 2"],
        ),
        (
            "a creature spell with power 1 or less",
            "Tarmogoyf",
            &[],
            Some("Forest"),
            &[],
        ),
        (
            "a spell with mana value 3 or less",
            "Blitz Automaton",
            &[],
            None,
            &["Blitz Automaton 3"],
        ),
        (
            "a spell with mana value 3 or less",
            "Blitz Automaton",
            &["Yixlid Jailer"],
            None,
            &["Blitz Automaton 3"],
        ),
    ];
    for (spell, card, permanents, other, want) in cases {
        let setup = || {
            let mut t = board();
            let types = &subtype_lists().creature;
            let zombie = types.iter().position(|s| s == "Zombie").unwrap();
            for c in permanents {
                t.answer(P0, DecisionKind::Option, Answer::Index(zombie));
                t.enter(P0, c);
            }
            t.settle();
            if let Some(c) = other {
                t.graveyard(P0, c);
            }
            let c = t.graveyard(P0, card);
            let text =
                format!("You may cast {spell} from your graveyard without paying its mana cost.");
            let def = card_from_text("Made Up", "{R}", "Sorcery", None, &text);
            let s = t.custom(P0, def, Zone::Hand(P0));
            mana(&mut t, 1);
            t.cast(P0, s).go();
            no_mana(&mut t);
            (t, c)
        };
        let got = castable(&setup, Zone::Graveyard(P0));
        assert_eq!(got, want, "{spell}: {card} with {permanents:?}, {other:?}");
    }
    // Quistis Trepe: "When Quistis Trepe enters, you may cast target instant or sorcery card from
    // a graveyard, ...": Gush for its alternative cost, without the mana for {4}{U}.
    for jailer in [false, true] {
        let quistis = || {
            let mut t = board();
            if jailer {
                t.battlefield(P0, "Yixlid Jailer");
            }
            t.lands(P0, "Island", 2);
            let gush = t.graveyard(P0, "Gush");
            t.answer_targets(P0, &[gush.into()]);
            t.enter(P0, "Quistis Trepe");
            t.settle();
            (t, gush)
        };
        let got = castable_and(&quistis, Zone::Graveyard(P0), &|t, _| {
            assert_eq!(t.hand_size(P0), 2, "two Islands returned");
        });
        assert_eq!(got, ["Gush 5"], "Yixlid Jailer {jailer}");
        // Lurrus of the Dream-Den: "Once during each of your turns, you may cast a permanent spell
        // with mana value 2 or less from your graveyard."
        let mut t = board();
        t.battlefield(P0, "Lurrus of the Dream-Den");
        if jailer {
            t.battlefield(P0, "Yixlid Jailer");
        }
        let c = t.graveyard(P0, "Autonomous Assembler");
        assert_eq!(may_cast(&mut t, c), ["Autonomous Assembler 2"], "{jailer}");
        t.cast(P0, c)
            .method(CastMethod::Keyword(KeywordKind::Prototype))
            .go();
        t.resolve_all();
        assert_eq!((t.pt(c), t.g.mana_value_of(t.g.current(c))), ((2, 2), 2));
    }
}

// --- "Cast a [quality] card" -------------------------------------------------------------------

/// The red instant and sorcery spells of [`CARDS`].
const RED: &[&str] = &[
    "Fire",
    "Assault",
    "Wear",
    "Cut",
    "Stomp",
    "Shatterskull Smashing",
    "Blaze",
];

/// "When Garruk's Horde says that you may cast the top card of your library if it's a creature
/// card, we don't really mean that. ... We really mean that you may cast the top card of your
/// library if you cast it as a creature spell." (Eli Shiffrin, April 10, 2020.)
#[test]
fn a_quality_of_the_card_to_cast_is_asked_of_each_spell() {
    cr!("601.3e", "709.3a", "712.8c", "716.3a", "719.3a", "721.3a");
    interp!("cast-a-card-with-a-quality-judges-each-spell");
    // Chandra Ablaze: "Cast any number of red instant and/or sorcery cards from your graveyard
    // without paying their mana costs."
    let ablaze = |card: &str| {
        let mut t = board();
        let chandra = t.battlefield(P0, "Chandra Ablaze");
        t.g.add_counters(chandra.into(), "loyalty", 5, None);
        let c = t.graveyard(P0, card);
        t.activate(P0, chandra, 2, &[]).unwrap();
        (t, c)
    };
    for (card, spells) in CARDS {
        let got = castable(&|| ablaze(card), Zone::Graveyard(P0));
        let want = those(spells, |(n, _)| RED.contains(n));
        assert_eq!(got, want, "Chandra Ablaze: {card}");
    }
    // Summon: Esper Valigarmanda: "II — ... You may cast an instant or sorcery card exiled with
    // this Saga, and mana of any type can be spent to cast that spell": each half for its own
    // cost.
    for (card, spells) in CARDS {
        if !INSTANTS_AND_SORCERIES.contains(&spells[0].0) {
            continue;
        }
        let esper = || {
            let mut t = board();
            let c = t.graveyard(P1, card);
            let saga = t.enter(P0, "Summon: Esper Valigarmanda");
            t.resolve_all();
            assert_eq!(t.zone(c), Zone::Exile, "exiled by chapter I");
            t.lands(P0, "Forest", 5);
            t.g.add_counters(saga.into(), "lore", 1, None);
            t.settle();
            assert_eq!(t.stack_len(), 1, "chapter II");
            t.answer(P0, DecisionKind::X, Answer::Number(0));
            (t, c)
        };
        let want = those(spells, |(n, _)| *n != "Ancestral Vision");
        assert_eq!(castable(&esper, Zone::Exile), want, "Valigarmanda: {card}");
    }
    // The Holodeck: "you may play a permanent card you own from outside the game or from your
    // graveyard": also the land on the back of Shatterskull Smashing.
    for (card, spells) in CARDS {
        let mut t = board();
        t.battlefield(P0, "The Holodeck");
        let c = t.graveyard(P0, card);
        let mut want = those(spells, |(n, _)| !INSTANTS_AND_SORCERIES.contains(n));
        if card.starts_with("Cut") {
            // (With its own ability, CR 702.127a.)
            want.push("Ribbons 2".into());
        }
        assert_eq!(may_cast(&mut t, c), want, "The Holodeck: {card}");
        let land = t.play_land(P0, c).is_ok();
        assert_eq!(land, card.starts_with("Shatterskull"), "{card}");
    }
}

/// Yennett's ability is on the stack, with `card` on top of P0's library.
fn yennett(card: &str) -> (TestGame, ObjectId) {
    let mut t = board();
    let y = t.battlefield(P0, "Yennett, Cryptic Sovereign");
    let c = t.library_top(P0, card);
    let attack = Answer::Attackers(vec![(y, P1.into())]);
    t.answer(P0, DecisionKind::Attackers, attack);
    t.set_step(P0, Step::BeginningOfCombat);
    t.advance_to(P0, Step::DeclareAttackers);
    t.settle();
    assert_eq!(t.stack_len(), 1, "Yennett's ability triggered");
    (t, c)
}

/// "Reveal the top card of your library. You may cast it without paying its mana cost if its
/// mana value is odd. If you don't cast it, draw a card."
#[test]
fn yennett_asks_whether_the_mana_value_of_each_spell_is_odd() {
    cr!("601.3e", "202.3d", "709.3a", "712.8c", "716.3a", "719.3a", "721.3a");
    interp!("yennett-asks-the-mana-value-of-the-spell");
    for (card, spells) in CARDS {
        let got = castable(&|| yennett(card), Zone::Hand(P0));
        let want = those(spells, |(_, mv)| mv % 2 == 1);
        assert_eq!(got, want, "{card}");
    }
}

/// "If it's red, you may cast it this turn" (Chandra, Dressed to Kill), "If an instant or
/// sorcery card is exiled this way, you may cast it for as long as you control this creature"
/// (Taster of Wares): asked before there's a permission, of the card in exile; then it may be
/// cast as anything it could be.
#[test]
fn a_quality_asked_before_the_permission_is_asked_of_the_card() {
    cr!("601.3e", "709.4", "709.4b", "709.4c", "712.6a", "716.4", "719.4", "721.4");
    interp!("cast-a-card-with-a-quality-judges-each-spell");
    ruling!(
        "Chandra, Dressed to Kill",
        "If the card is red, but the spell that card becomes somehow isn’t red, you may still cast it."
    );
    let red_card = [
        "Fire // Ice",
        "Assault // Battery",
        "Wear // Tear",
        "Cut // Ribbons",
        "Bonecrusher Giant // Stomp",
        "Shatterskull Smashing // Shatterskull, the Hammer Pass",
        "Blaze",
    ];
    for (card, spells) in CARDS {
        let mut t = board();
        let chandra = t.battlefield(P0, "Chandra, Dressed to Kill");
        let c = t.library_top(P0, card);
        t.activate(P0, chandra, 1, &[]).unwrap();
        t.resolve_all();
        assert_eq!(t.zone(c), Zone::Exile);
        let want = those(spells, |_| red_card.contains(card));
        assert_eq!(may_cast(&mut t, c), want, "Chandra: {card}");
    }
    for (card, spells) in CARDS {
        let mut t = board();
        let c = t.hand(P1, card);
        t.answer_targets(P0, &[P1.into()]);
        t.enter(P0, "Taster of Wares");
        t.settle();
        t.g.resolve_top();
        assert_eq!(t.zone(c), Zone::Exile);
        let such_card = INSTANTS_AND_SORCERIES.contains(&spells[0].0);
        let want = those(spells, |(n, _)| such_card && *n != "Ancestral Vision");
        assert_eq!(may_cast(&mut t, c), want, "Taster of Wares: {card}");
    }
}

/// A target is a card (CR 109.2a), and what's asked of it is asked of the card where it is: an
/// adventurer card in a graveyard is no instant card (so Matt Tabak of Wizards on Emet-Selch,
/// July 1, 2025, https://bsky.app/profile/wotcmatt.bsky.social/post/3lswnz36fes2a). Once it's
/// chosen, it, or a copy of it, may be cast as anything it could be, now or later (Sept 23, 2025,
/// on Shiko and a modal double-faced card, .../post/3lzjxcxybgc2c).
#[test]
fn a_card_targeted_for_its_quality_can_be_cast_as_any_spell_it_could_be() {
    cr!(
        "109.2a", "115.1", "601.3e", "603.3d", "707.12", "709.4", "712.6a", "712.8b", "716.4",
        "721.4"
    );
    // "Whenever one or more opponents lose life, you may cast target instant or sorcery card
    // from your graveyard."
    for (card, spells) in CARDS {
        let emet = || {
            let mut t = board();
            t.battlefield(P0, "Emet-Selch of the Third Seat");
            let c = t.graveyard(P0, card);
            mana(&mut t, 7);
            t.answer(P0, DecisionKind::X, Answer::Number(0));
            t.g.lose_life(P1, 1);
            t.settle();
            (t, c)
        };
        let such_card = INSTANTS_AND_SORCERIES.contains(&spells[0].0);
        assert_eq!(emet().0.stack_len(), such_card as usize, "{card}");
        if !such_card {
            continue;
        }
        let mut want = those(spells, |(n, _)| *n != "Ancestral Vision");
        // (Its aftermath lets it be cast only from a graveyard.)
        if *card == "Cut // Ribbons" {
            want.push("Ribbons 2".into());
        }
        assert_eq!(castable(&emet, Zone::Graveyard(P0)), want, "{card}");
    }
    // "You may cast target creature card in a graveyard this turn."
    for (card, spells) in CARDS {
        let mut t = board();
        let lich = t.battlefield(P0, "Havengul Lich");
        let c = t.graveyard(P1, card);
        mana(&mut t, 1);
        let creature_card =
            !INSTANTS_AND_SORCERIES.contains(&spells[0].0) && spells[0].0 != "Cramped Vents";
        let activated = t.activate(P0, lich, 0, &[c.into()]);
        assert_eq!(activated.is_ok(), creature_card, "Havengul Lich: {card}");
        if creature_card {
            t.g.resolve_top();
        }
        let want = those(spells, |_| creature_card);
        assert_eq!(may_cast(&mut t, c), want, "Havengul Lich: {card}");
    }
    // "Exile target nonland card with mana value 3 or less from your graveyard. Copy it, then you
    // may cast the copy without paying its mana cost."
    let small = [
        "Wear // Tear",
        "Giant Killer // Chop Down",
        "Bonecrusher Giant // Stomp",
        "Valki, God of Lies // Tibalt, Cosmic Impostor",
        "Cosima, God of the Voyage // The Omenkeel",
        "Shatterskull Smashing // Shatterskull, the Hammer Pass",
        "Delver of Secrets // Insectile Aberration",
        "Encouraging Aviator // Jump",
        "Blaze",
        "Ancestral Vision",
        "Grizzly Bears",
        "Gwen Stacy // Ghost-Spider",
    ];
    let gwen: (&str, Spells) = (
        "Gwen Stacy // Ghost-Spider",
        &[("Gwen Stacy", 2), ("Ghost-Spider", 5)],
    );
    for (card, spells) in CARDS.iter().chain([&gwen]) {
        let want = those(spells, |_| small.contains(card));
        let mut got = Vec::new();
        for i in 0..want.len().max(1) {
            let mut t = board();
            t.graveyard(P0, card);
            t.enter(P0, "Shiko, Paragon of the Way");
            t.settle();
            if t.stack_len() == 0 {
                break;
            }
            let from = t.asked().len();
            t.answer_yes(P0, true);
            t.answer(P0, DecisionKind::Option, Answer::Index(i));
            t.g.resolve_top();
            got.extend(top_spell(&t));
            let ways = t.asked().split_off(from).into_iter();
            let ways = ways.filter_map(|(_, d)| match d {
                Decision::ChooseOption { options, .. } => Some(options.len()),
                _ => None,
            });
            assert_eq!(ways.max().unwrap_or(1), want.len(), "{card}");
        }
        assert_eq!(got, want, "{card}");
    }
}

/// The compiled effect of a sorcery with the text `text`, or `None` if it isn't understood.
fn compiled(text: &str) -> Option<String> {
    use mtg_engine::card::Layout;
    use mtg_engine::oracle::{compile, CompileContext};
    let type_line = TypeLine::parse("Sorcery");
    let ctx = CompileContext {
        card_name: "Probe",
        full_name: "Probe",
        type_line: &type_line,
        layout: Layout::Normal,
        face_index: 0,
        keywords: &[],
        power: None,
        toughness: None,
    };
    let c = compile(text, &ctx);
    let kinds = c.abilities.iter().map(|a| format!("{:?}", a.kind));
    c.unsupported.is_empty().then(|| kinds.collect())
}

/// Every way to ask something of the spell is read as that, whatever the order of the words;
/// what the engine wouldn't do exactly isn't understood, rather than read as asked of the card.
#[test]
fn each_wording_that_names_the_spell_is_about_the_spell() {
    cr!("601.3e", "202.3e", "608.2h");
    let exile = |rest: &str| compiled(&format!("Exile the top card of your library. {rest}"));
    let free = "You may cast that card without paying its mana cost";
    for (amount, conditions) in [
        (
            "4 or less",
            vec![
                "the spell's mana value is 4 or less",
                "that spell's mana value is 4 or less",
                "the resulting spell's mana value is 4 or less",
                "it's a spell with mana value 4 or less",
            ],
        ),
        (
            "Mountains",
            vec![
                "the spell's mana value is less than or equal to the number of Mountains you control",
                "that spell's mana value is equal to or less than the number of Mountains you control",
                "it's a spell with mana value less than or equal to the number of Mountains you control",
            ],
        ),
    ] {
        let first = exile(&format!("{free} if {}.", conditions[0]));
        assert!(first.is_some(), "{amount}");
        for c in conditions {
            assert_eq!(exile(&format!("{free} if {c}.")), first, "{c}");
            let r = free.replacen("You", "you", 1);
            assert_eq!(exile(&format!("If {c}, {r}.")), first, "{c}, first");
        }
    }
    // A permission that lasts: a number is the same whenever it's read.
    let turn = "You may cast that card this turn";
    let such = exile(&format!(
        "{turn} if it's a spell with mana value 4 or less."
    ));
    assert!(such.is_some());
    let that = exile(&format!("{turn} if that spell's mana value is 4 or less."));
    assert_eq!(that, such);
    // Words about the card after the cast ask the spell too; before it, the card.
    for (of_the_card, of_the_spell) in [
        (
            "that card's mana value is 4 or less",
            "that spell's mana value is 4 or less",
        ),
        (
            "its mana value is 4 or less",
            "that spell's mana value is 4 or less",
        ),
        (
            "it's an instant or sorcery card",
            "it's an instant or sorcery spell",
        ),
        ("that card is a creature card", "it's a creature spell"),
        ("it's red", "it's a red spell"),
    ] {
        for (cast, before) in [
            (turn, "you may cast that card this turn"),
            (free, "you may cast that card without paying its mana cost"),
        ] {
            let after = exile(&format!("{cast} if {of_the_card}."));
            assert!(after.is_some(), "{of_the_card}");
            let spell = exile(&format!("{cast} if {of_the_spell}."));
            assert_eq!(after, spell, "{of_the_card}");
            let first = exile(&format!("If {of_the_card}, {before}."));
            assert!(first.is_some() && first != after, "{of_the_card}, first");
        }
    }
    for text in [
        // For its mana cost, {X} would have to be kept within the amount.
        "You may cast that card if that spell's mana value is 4 or less.",
        "You may cast that card if it's a spell with mana value 4 or less.",
        "If that spell's mana value is 4 or less, you may cast that card.",
        // Read now, or whenever the card is cast?
        "You may cast that card this turn if that spell's mana value is less than the number of Mountains you control.",
        // A land that's played isn't a spell.
        "You may play that card this turn if that spell's mana value is 4 or less.",
        "If it's an instant spell, you may play that card this turn.",
        // (No card asks for a spell that isn't something.)
        "You may cast that card without paying its mana cost if it isn't a creature card.",
        // Not of a card named as such, among others.
        "You may cast an instant card from among them without paying its mana cost.",
        // An amount that changes with what the spell is.
        "You may cast that card without paying its mana cost if the spell's mana value is less than its power.",
    ] {
        assert_eq!(exile(text), None, "{text}");
    }
    for text in [
        "You may cast target card from your graveyard without paying its mana cost if it's an instant spell.",
        "You may cast target card from your graveyard without paying its mana cost if that spell's mana value is 3 or less.",
        "You may cast an instant card from your hand without paying its mana cost.",
        "You may cast a spell with mana value 3 or less from your hand.",
    ] {
        assert_eq!(compiled(text), None, "{text}");
    }
}
