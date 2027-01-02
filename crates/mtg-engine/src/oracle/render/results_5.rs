//! Rendering round-5 results grammar (`patterns::results_5`): "Each of them enters with
//! an additional +1/+1 counter on it if it's a creature and an additional loyalty counter
//! on it if it's a planeswalker." after a move onto the battlefield (Semester's End).

use super::*;

impl Renderer<'_> {
    /// Several self-replacement effects of one move onto the battlefield (CR 614.15), each
    /// giving counters to what enters as a permanent of a type: the move, then "It enters with
    /// X additional +1/+1 counters on it if it's a creature and X additional charge counters
    /// on it if it's a Spacecraft, where X is [value]" (Chief Montgomery Scott).
    pub(crate) fn enters_with_by_type(&mut self, e: &Effect) -> Option<String> {
        let mut parts: Vec<(&Filter, &CounterKind, &Value)> = Vec::new();
        let mut inner = e;
        while let Effect::SelfReplace {
            replacement:
                ReplacementDef {
                    event: ReplacementEvent::EntersBattlefield(f),
                    action: ReplacementAction::EnterWithCounters(kind, n),
                    self_replacement: true,
                    optional: false,
                },
            effect,
        } = inner
        {
            parts.push((f, kind, n));
            inner = effect;
        }
        let one = matches!(parts.first()?.2, Value::Const(1));
        let same = |n: &Value| format!("{n:?}") == format!("{:?}", parts[0].2);
        if parts.len() < 2
            || !parts.iter().all(|p| same(p.2))
            || !matches!(inner, Effect::Move { to, .. } if to.zone == ZoneKind::Battlefield)
        {
            return None;
        }
        let it = match inner {
            Effect::Move {
                what:
                    Sel::Choose {
                        count: Value::Const(1),
                        ..
                    },
                ..
            } => "It enters",
            _ => "Each of them enters",
        };
        let moved = self.effect(inner);
        let mut each = Vec::new();
        for (f, kind, _) in &parts {
            let ty = self.noun_det(f, nouns::Det::A);
            let kind = counter_name(kind);
            each.push(match one {
                true => format!("an additional {kind} on it if it's {ty}"),
                false => format!("X additional {} on it if it's {ty}", plural(&kind)),
            });
        }
        let x = match one {
            true => String::new(),
            false => format!(", where X is {}", self.value(parts[0].2)),
        };
        let each = each.join(" and ");
        Some(format!("{moved}. {it} with {each}{x}"))
    }
}

impl Renderer<'_> {
    /// Values about noted information (`kw/noted_info.rs`).
    pub(crate) fn noted_value(&mut self, name: &str) -> Option<String> {
        use crate::kw::noted_info as n;
        if name == n::GREATEST_NOTED_THIS_TURN {
            return Some("the greatest number noted for it this turn".into());
        }
        let slot: u8 = name.strip_prefix(n::NOTED_TYPES_OF_TARGET)?.parse().ok()?;
        let t = self.target_mention(slot, players::Case::Obj);
        Some(format!("the number of creature types noted for {t}"))
    }
}

impl Renderer<'_> {
    /// `TargetOf(all abilities on the stack from [objects])`: "the target of an ability
    /// from [an object]".
    pub(crate) fn target_of_ability_from(&mut self, f: &Filter) -> Option<String> {
        let Filter::TargetOf(s) = f else {
            return None;
        };
        let Sel::All(Filter::And(v)) = s.as_ref() else {
            return None;
        };
        let [Filter::InZone(ZoneKind::Stack), Filter::AbilityFrom(src)] = v.as_slice() else {
            return None;
        };
        let n = self.noun_det(src, nouns::Det::A);
        Some(format!("the target of an ability from {n}"))
    }
}
