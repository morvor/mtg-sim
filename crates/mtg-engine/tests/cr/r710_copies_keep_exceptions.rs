//! CR 707.3 with 710.2: a copy of a flip card uses the side of its own status. So does a copy of
//! what's only partly a flip card: of a copy of one with exceptions (CR 707.9b), and of a merged
//! permanent with one among its components (CR 731.2h).

use crate::merged_permanents_second_look::main_phase;
use crate::r614_audit_common::{cast_resolve, obj, supported};
use crate::r730_merging::mutate_with;
use mtg_engine::card::card;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::FaceState;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

/// `name`, cast by `p`, is on the battlefield as a copy of `of`.
fn copy_with(t: &mut TestGame, p: PlayerId, name: &str, of: ObjectId) -> ObjectId {
    supported(name);
    t.set_step(p, Step::PrecombatMain);
    t.answer_yes(p, true);
    t.answer_choose(p, &[obj(of)]);
    cast_resolve(t, p, name, &[]);
    let copy = *t.g.battlefield.last().expect("the copy");
    assert_ne!(copy, of, "{}", t.dump_log());
    copy
}

/// The name of `id`, whether it's legendary, whether it's an artifact, its subtypes, and its power
/// and toughness (if it's a creature).
type What = (&'static str, bool, bool, &'static str, Option<(i32, i32)>);

fn is(t: &TestGame, id: ObjectId, (name, legendary, artifact, subtypes, size): What) -> bool {
    let c = &t.obj(id).chars;
    let types: Vec<&str> = c.subtypes.iter().map(|s| s.as_str()).collect();
    c.name == name
        && c.supertypes.contains(Supertype::Legendary) == legendary
        && c.is(CardType::Artifact) == artifact
        && types.join(" ") == subtypes
        && c.is_creature().then(|| t.pt(id)) == size
}

#[test]
fn a_copy_of_a_flip_card_with_exceptions_keeps_them_as_it_flips() {
    cr!("707.3", "707.9b", "110.5b", "710.2");
    ruling!(
        "Spark Double",
        "this exception is copiable. If something else copies Spark Double later, that copy also"
    );
    let (akki, tok) = ("Akki Lavarunner", "Tok-Tok, Volcano Born");
    let (rune, essence) = ("Rune-Tail, Kitsune Ascendant", "Rune-Tail's Essence");
    let sakashima = "Sakashima the Impostor";
    let (warrior, shaman) = ("Goblin Warrior", "Goblin Shaman");
    // What copies the flip card, the flip card, what a copy of that is until it flips, and then.
    let boards: [(&str, &str, What, What); 4] = [
        (
            "Quicksilver Gargantuan",
            akki,
            (akki, false, false, warrior, Some((7, 7))),
            (tok, true, false, shaman, Some((7, 7))),
        ),
        (
            "Phyrexian Metamorph",
            akki,
            (akki, false, true, warrior, Some((1, 1))),
            (tok, true, true, shaman, Some((2, 2))),
        ),
        (
            sakashima,
            akki,
            (sakashima, true, false, warrior, Some((1, 1))),
            (sakashima, true, false, shaman, Some((2, 2))),
        ),
        (
            "Spark Double",
            rune,
            (rune, false, false, "Fox Monk", Some((2, 2))),
            (essence, false, false, "", None),
        ),
    ];
    for (copier, flip_card, before, after) in boards {
        for flipped_already in [false, true] {
            let mut t = main_phase();
            let original = t.battlefield(P0, flip_card);
            let first = copy_with(&mut t, P0, copier, original);
            if flipped_already {
                assert!(flip::flip(&mut t.g, first));
                t.settle();
                assert!(is(&t, first, after), "{copier}: {:?}", t.obj(first).chars);
            }
            // The other player's copy of that isn't flipped yet.
            let second = match t.obj(first).chars.is_creature() {
                true => "Clone",
                false => "Copy Enchantment",
            };
            let copy = copy_with(&mut t, P1, second, first);
            assert!(is(&t, copy, before), "of {copier}: {:?}", t.obj(copy).chars);
            assert!(flip::flip(&mut t.g, copy));
            t.settle();
            assert!(is(&t, copy, after), "of {copier}: {:?}", t.obj(copy).chars);
            // The rules text and the abilities are the side's too, with those of the exception.
            let printed = card(flip_card).characteristics(FaceState::Flipped);
            let c = &t.obj(copy).chars;
            assert_eq!(c.rules_text, printed.rules_text, "{copier}");
            let texts = |of: &object::Characteristics| -> Vec<String> {
                of.abilities.iter().map(|a| a.text.to_string()).collect()
            };
            let mut expected = texts(&printed);
            if copier == sakashima {
                let returns = "{2}{U}{U}: Return ~ to its owner's hand at the beginning of the \
                               next end step.";
                expected.push(returns.to_string());
            }
            assert_eq!(texts(c), expected, "{copier}");
        }
    }
}

#[test]
fn a_copy_of_a_merged_permanent_with_a_flip_card_beneath_flips_itself() {
    cr!("707.3", "110.5b", "710.2", "731.2a", "731.2h");
    supported("Akki Lavarunner");
    // Gemrazer on top of Akki Lavarunner: a 4/4 Gemrazer with haste until it flips, then with
    // protection from red. A Clone of it isn't flipped, whether or not it is.
    let gemrazer = |t: &TestGame, id: ObjectId, flipped: bool| {
        let c = &t.obj(id).chars;
        let has = |k| t.obj(id).has_keyword(k);
        assert_eq!((c.name.as_str(), t.pt(id)), ("Gemrazer", (4, 4)));
        assert!(has(KeywordKind::Reach) && has(KeywordKind::Trample));
        assert_eq!(has(KeywordKind::Haste), !flipped);
        assert_eq!(has(KeywordKind::Protection), flipped);
        assert!(!c.supertypes.contains(Supertype::Legendary));
    };
    for flipped_already in [false, true] {
        let mut t = main_phase();
        let one = t.battlefield(P0, "Akki Lavarunner");
        mutate_with(&mut t, P0, "Gemrazer", one, true);
        if flipped_already {
            assert!(flip::flip(&mut t.g, one));
            t.settle();
        }
        gemrazer(&t, one, flipped_already);
        let copy = copy_with(&mut t, P1, "Clone", one);
        gemrazer(&t, copy, false);
        assert!(flip::flip(&mut t.g, copy));
        t.settle();
        gemrazer(&t, copy, true);
        gemrazer(&t, one, flipped_already);
    }
}

#[test]
fn a_token_copy_of_a_flipped_permanent_is_created_unflipped() {
    cr!("110.5b", "701.7b", "707.3", "710.2");
    for name in ["Mythos of Illuna", "Divine Visitation"] {
        supported(name);
    }
    // Homura, Human Ascendant has flipped into Homura's Essence, which isn't a creature. Mythos of
    // Illuna: "Create a token that's a copy of target permanent. If {R}{G} was spent to cast this
    // spell, instead create a token that's a copy of that permanent, except the token has 'When
    // this token enters, ...'" That's a creature token, unflipped, for which Divine Visitation's
    // controller gets an Angel instead: "If one or more creature tokens would be created under
    // your control, that many 4/4 white Angel creature tokens ... are created instead."
    let homura = "Homura, Human Ascendant";
    for with_exception in [false, true] {
        for visitation in [false, true] {
            let mut t = main_phase();
            let one = t.battlefield(P1, homura);
            assert!(flip::flip(&mut t.g, one));
            t.settle();
            assert_eq!(t.obj(one).chars.name, "Homura's Essence");
            assert!(!t.obj(one).chars.is_creature());
            if visitation {
                t.battlefield(P0, "Divine Visitation");
            }
            let mythos = t.hand(P0, "Mythos of Illuna");
            let pool = &mut t.g.players[P0.idx()].mana_pool;
            pool.add_type(ManaType::U, 2);
            match with_exception {
                true => [ManaType::R, ManaType::G].map(|c| pool.add_type(c, 1)),
                false => [ManaType::U, ManaType::B].map(|c| pool.add_type(c, 1)),
            };
            t.cast(P0, mythos).target(one).go();
            t.resolve_all();
            let token = *t.g.battlefield.last().expect("the token");
            assert!(t.obj(token).is_token(), "{}", t.dump_log());
            let c = &t.obj(token).chars;
            let expected = if visitation { "Angel Token" } else { homura };
            let case = format!("{with_exception} {visitation}: {}", t.dump_log());
            assert_eq!(c.name, expected, "{case}");
            assert_eq!(t.pt(token), (4, 4), "{case}");
            let enters = |a: &&ability::Ability| a.text.starts_with("When this token enters");
            let enters = c.abilities.iter().filter(enters).count();
            assert_eq!(enters, usize::from(with_exception && !visitation), "{case}");
        }
    }
}
