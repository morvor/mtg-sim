//! "Each noncreature artifact loses all abilities and becomes an artifact creature with
//! power and toughness each equal to its mana value. If ~ leaves the battlefield, this
//! effect continues until end of turn." (Titania's Song): a static ability whose effect
//! goes on after its source leaves ([`StaticAbility::lingers`], `kw/lingering_statics.rs`).
//! In the first sentence of such a static ability "becomes" says what the objects are
//! while it applies, as "is" does.

use super::StaticPattern;
use crate::ability::*;
use crate::oracle::phrases::end;
use crate::oracle::CompileContext;

const RIDER: &str = ". if ~ leaves the battlefield, this effect continues until end of turn";

fn s_lingering(l: &str, text: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    let head = end(l.trim()).strip_suffix(RIDER)?;
    let n = head.len();
    // The first sentence in its original case.
    let first = text.trim().get(..n)?;
    let first = first.replacen(" becomes ", " is ", 1);
    let abilities = crate::oracle::parse_ability(&format!("{first}."), ctx)?;
    let [a] = abilities.as_slice() else {
        return None;
    };
    let AbilityKind::Static(s) = &a.kind else {
        return None;
    };
    // An unconditional effect of a permanent's static ability: the rule that keeps it going
    // (`kw/lingering_statics.rs`) applies what it was doing as its source left, with no
    // condition to check afterwards.
    if !matches!(s.effect, StaticEffect::Continuous { .. })
        || s.lingers.is_some()
        || s.condition.is_some()
        || s.is_cda
        || s.as_cast
        || s.zone != FunctionZone::Battlefield
    {
        return None;
    }
    let mut s = s.clone();
    s.lingers = Some(Duration::EndOfTurn);
    Some(vec![AbilityDef::with_link(
        AbilityKind::Static(s),
        text,
        a.link,
    )])
}

inventory::submit! { StaticPattern { name: "[static ability]. If ~ leaves the battlefield, this effect continues until end of turn.", priority: 100, parse: s_lingering } }
