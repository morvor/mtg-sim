//! "that creature's controller chooses a creature that ~ could enchant. If the player does,
//! return ~ to the battlefield under your control attached to that creature. If they
//! don't, return ~ to the battlefield under your control as a non-Aura enchantment. It
//! loses "enchant creature" and gains "..."" (Takklemaggot,
//! `oracle/patterns/return_aura_chosen_host_or_non_aura.rs`).

use super::players::Case;
use super::*;
use crate::granted_captures::CAPTURED_PLAYER;
use crate::oracle::patterns::return_aura_chosen_host_or_non_aura::CHOSEN_HOST;

impl Renderer<'_> {
    pub(crate) fn aura_chosen_host_or_non_aura(&mut self, v: &[Effect]) -> Option<(String, usize)> {
        let [Effect::Store {
            var: p,
            sel: Sel::Players(chooser),
        }, Effect::Store {
            var: c,
            sel:
                Sel::Choose {
                    chooser: PlayerRef::Var(cv),
                    filter: Filter::And(host),
                    count: Value::Const(1),
                    up_to: false,
                    ..
                },
        }, Effect::If {
            cond: Condition::SelNonEmpty(Sel::Var(cond)),
            then,
            otherwise,
        }, ..] = v
        else {
            return None;
        };
        if *p != CAPTURED_PLAYER || *cv != CAPTURED_PLAYER || *c != CHOSEN_HOST || *cond != *c {
            return None;
        }
        let [Filter::Type(t), Filter::InZone(ZoneKind::Battlefield), Filter::CanBeAttachedBy(of)] =
            host.as_slice()
        else {
            return None;
        };
        let (
            Effect::Move {
                what: Sel::This,
                to: attached,
            },
            Effect::Move {
                what: Sel::This,
                to: non_aura,
            },
        ) = (then.as_ref(), otherwise.as_ref())
        else {
            return None;
        };
        if !matches!(of.as_ref(), Sel::This)
            || !matches!(&attached.attached_to, Some(Sel::Var(x)) if x == c)
        {
            return None;
        }
        let [Modification::RemoveSubtypes(st), rest @ ..] = non_aura.with_mods.as_slice() else {
            return None;
        };
        if !matches!(st.as_slice(), [a] if a.as_str() == "Aura") {
            return None;
        }
        let who = self.player(chooser, Case::Subj);
        let noun = self.noun_det(&Filter::Type(*t), nouns::Det::A);
        let me = self.me();
        let mut base = attached.clone();
        base.attached_to = None;
        let ret = self.effect(&Effect::Move {
            what: Sel::This,
            to: base,
        });
        let mods = self.mods_vp(rest, true);
        Some((
            format!(
                "{who} chooses {noun} that {me} could enchant. If the player does, {ret} attached to that creature. If they don't, {ret} as a non-Aura enchantment. It {mods}"
            ),
            3,
        ))
    }
}
