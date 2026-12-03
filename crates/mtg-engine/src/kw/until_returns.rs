//! "When an exiled card enters under your control this way" (Lagrella, the Magpie): the
//! cards an "until" effect returned (CR 610.3), as recorded by `until::check_untils` in
//! the linked-object store. A card exiled with such an effect that another effect puts
//! onto the battlefield didn't enter "this way" (Lagrella's ruling: "This way refers to
//! cards entering the battlefield as a result of Lagrella leaving the battlefield").

use crate::eval::Ctx;
use crate::game::Game;
use crate::keywords::KeywordKind;
use crate::kw::{KeywordRegistration, KeywordRules};
use crate::linked_notes::{LinkKey, Noted};
use crate::types::ObjectId;
use crate::until::RETURNED_BY_UNTIL;

struct UntilReturns;

impl KeywordRules for UntilReturns {
    fn kinds(&self) -> &'static [KeywordKind] {
        &[]
    }
    /// The card (as it last existed in exile) was returned by the "until" effect that
    /// exiled it.
    fn custom_filter(&self, g: &Game, name: &str, id: ObjectId, _ctx: &Ctx) -> Option<bool> {
        (name == RETURNED_BY_UNTIL).then(|| {
            g.linked_notes
                .records(&LinkKey::rule(RETURNED_BY_UNTIL))
                .iter()
                .any(|r| r[0] == Noted::Object(id))
        })
    }
}

inventory::submit! { KeywordRegistration(&UntilReturns) }
