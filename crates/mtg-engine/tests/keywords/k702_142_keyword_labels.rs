//! CR 702.142a, 702.177a, 702.193a: a keyword such as boast adds rules to the activated ability that
//! follows it ("Boast — [Cost]: [Effect]"). The engine finds the keyword by that label
//! ([`ability_from_keyword`]).

use mtg_engine::ability::{Ability, AbilityDef};
use mtg_engine::card::card;
use mtg_engine::keyword_impls::ability_from_keyword;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::*;

#[test]
fn an_ability_has_the_keyword_whose_whole_name_labels_it() {
    cr!("702.142a", "702.177a", "702.193a");
    for (name, keyword) in [
        ("Dragonkin Berserker", KeywordKind::Boast),
        ("Pacesetter Paragon", KeywordKind::Exhaust),
        ("Unliving Legionnaire", KeywordKind::PowerUp),
    ] {
        let labeled = |a: &Ability| ability_from_keyword(a) == Some(keyword);
        let c = card(name);
        assert!(c.front().chars.abilities.iter().any(labeled), "{name}");
    }
    let elves = card("Llanowar Elves").front().chars.abilities[0].clone();
    assert_eq!(ability_from_keyword(&elves), None);
    // Every keyword's name, alone (an ability the keyword stands for) or before a dash. Not as the
    // beginning of something else, nor after an ability word.
    let of = |text: String| ability_from_keyword(&AbilityDef::new(elves.kind.clone(), text));
    for k in KeywordKind::ALL {
        let n = k.name();
        assert_eq!(of(n.into()), Some(*k), "{n}");
        assert_eq!(of(format!("{n} — {{1}}: Draw a card.")), Some(*k), "{n}");
        assert_eq!(of(format!("{n} two — {{1}}: Draw a card.")), None, "{n}");
        assert_eq!(of(format!("{n}—{{1}}: Draw a card.")), None, "{n}");
        assert_eq!(of(format!("Valiant — {n} — Draw a card.")), None, "{n}");
    }
}
