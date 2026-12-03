//! Permissions to cast cards from unusual zones at unusual times:
//!
//! - "While you're searching your library, you may cast ~ from your library."
//!   ([`GameRule::CastWhileSearching`], functioning in the library).

use super::StaticPattern;
use crate::ability::*;
use crate::oracle::phrases::end;
use crate::oracle::CompileContext;

fn cast_while_searching(l: &str, text: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    if ctx.is_spell() {
        return None;
    }
    if end(l).trim() != "while you're searching your library, you may cast ~ from your library" {
        return None;
    }
    let mut s = StaticAbility::new(StaticEffect::Rule(GameRule::CastWhileSearching(Filter::Source)));
    s.zone = FunctionZone::Library;
    Some(vec![AbilityDef::new(AbilityKind::Static(s), text)])
}

inventory::submit! { StaticPattern { name: "cast ~ from your library while searching it", priority: 100, parse: cast_while_searching } }
