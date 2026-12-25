//! "... until a player casts a creature spell" (Soul Sculptor: "Target creature becomes an
//! enchantment and loses all abilities until a player casts a creature spell."): a
//! duration that ends as any player casts a matching spell ([`Duration::UntilSpellCast`],
//! ended by `until::end_until_spell_cast`). Read by the duration suffixes
//! (`effects::duration_suffix`).

use crate::ability::*;
use crate::oracle::phrases::parse_object_phrase;

/// The duration and the text before it.
pub(crate) fn duration(s: &str) -> Option<(Duration, &str)> {
    let (head, spell) = s.rsplit_once(" until a player casts ")?;
    let noun = spell
        .strip_prefix("a ")
        .or_else(|| spell.strip_prefix("an "))?;
    if !noun.ends_with(" spell") {
        return None;
    }
    let (f, false, tail) = parse_object_phrase(noun)? else {
        return None;
    };
    if !tail.trim().is_empty() {
        return None;
    }
    Some((Duration::UntilSpellCast(f), head))
}
