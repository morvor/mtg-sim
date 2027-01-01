//! 17lands' lists of Arena's ids: `cards.csv` (cards and tokens) and `abilities.csv` (the
//! texts of abilities). Both are in the public datasets (CC BY 4.0,
//! <https://www.17lands.com/public_datasets>); neither is in this repository.

use super::csv::Reader;
use std::collections::BTreeMap;
use std::io::{BufRead, BufReader};
use std::path::Path;

/// A row of `cards.csv`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LandsCard {
    /// As Arena names it: one face's or half's name for most cards with two, `A-` before the
    /// name of a card Arena changed.
    pub name: String,
    pub set: String,
    pub token: bool,
    /// "Creature - Zombie Cat".
    pub types: String,
}

/// The words of a type line, sorted, without "Token".
pub fn type_words(line: &str) -> Vec<String> {
    let line = line.replace('\u{2014}', "-");
    let mut v: Vec<String> = (line.split_whitespace())
        .filter(|w| *w != "-" && *w != "Token")
        .map(str::to_string)
        .collect();
    v.sort();
    v
}

impl LandsCard {
    /// The types of the front.
    pub fn front_types(&self) -> &str {
        self.types.split(" // ").next().unwrap_or("")
    }
    /// Whether a token is a copy of a card: one with its name and its types. (A Shapeshifter
    /// token isn't the card named Shapeshifter, which is an artifact.)
    pub fn copies_a_card(&self) -> bool {
        let words = |line: &str| {
            let mut v = type_words(line);
            v.retain(|w| w != "Legendary");
            v
        };
        let mine = words(self.front_types());
        let named = mtg_data::cards().all_by_name(&self.name);
        // (A Leviathan token is one of those our data has, not the card of the name.)
        let same = |token: bool| {
            named.iter().any(|c| {
                let line = c.type_line.as_deref().unwrap_or("");
                let is = match token {
                    true => c.layout == "token",
                    false => c.is_playable_card(),
                };
                is && words(line.split(" // ").next().unwrap_or("")) == mine
            })
        };
        !same(true) && same(false)
    }
}

/// The ids of one file, by what the file is.
#[derive(Clone, Debug, PartialEq)]
pub enum Ids {
    Cards(BTreeMap<u32, LandsCard>),
    /// The texts are in our symbols ([`symbols`]), with `CARDNAME` for the object itself.
    Abilities(BTreeMap<u32, String>),
}

/// Reads `cards.csv` or `abilities.csv`, told apart by their header; `None` for another
/// kind of file.
pub fn read(from: impl BufRead) -> std::io::Result<Option<Ids>> {
    let mut r = Reader::new(from);
    let Some(head) = r.read()? else {
        return Ok(None);
    };
    let head: Vec<String> = (head.iter())
        .map(|h| h.trim_start_matches('\u{feff}').to_string())
        .collect();
    let at = |name: &str| head.iter().position(|h| h == name);
    if let (Some(id), Some(name), Some(set), Some(rarity)) =
        (at("id"), at("name"), at("expansion"), at("rarity"))
    {
        let types = at("types").unwrap_or(usize::MAX);
        let mut out = BTreeMap::new();
        while let Some(row) = r.read()? {
            let Ok(n) = row.get(id).parse() else { continue };
            let card = LandsCard {
                name: row.get(name).to_string(),
                set: row.get(set).to_lowercase(),
                token: row.get(rarity) == "token",
                types: row.get(types).to_string(),
            };
            out.insert(n, card);
        }
        return Ok(Some(Ids::Cards(out)));
    }
    let (Some(id), Some(text), 2) = (at("id"), at("text"), head.len()) else {
        return Ok(None);
    };
    let mut out = BTreeMap::new();
    while let Some(row) = r.read()? {
        let text = row.get(text).trim();
        // Ids without a text are written "None".
        if let (Ok(n), false) = (row.get(id).parse(), matches!(text, "" | "None")) {
            out.insert(n, symbols(text));
        }
    }
    Ok(Some(Ids::Abilities(out)))
}

/// [`read`], from a file; `Ok(None)` when it isn't one of the two.
pub fn load(path: &Path) -> Result<Option<Ids>, String> {
    let err = |e: std::io::Error| format!("{}: {e}", path.display());
    read(BufReader::new(std::fs::File::open(path).map_err(err)?)).map_err(err)
}

/// Arena's symbols (`{o2oG}`, `{oT}`, `{o(W/P)}`, `{oSi}`) in the card data's (`{2}{G}`,
/// `{T}`, `{W/P}`, `{S}`).
pub fn symbols(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find("{o") {
        let Some(len) = rest[at..].find('}') else {
            break;
        };
        out.push_str(&rest[..at]);
        for s in rest[at + 2..at + len].split('o') {
            let s = s.trim_matches(['(', ')']);
            let s = match s {
                "Si" => "S",
                // A season's paw print.
                "H" => "P",
                s => s,
            };
            out.push_str(&format!("{{{s}}}"));
        }
        rest = &rest[at + len + 1..];
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_token_is_a_cards_copy_by_name_and_types() {
        let token = |name: &str, types: &str| LandsCard {
            name: name.into(),
            types: types.into(),
            token: true,
            ..Default::default()
        };
        assert!(!token("Shapeshifter", "Creature - Shapeshifter").copies_a_card());
        assert!(!token("Leviathan", "Creature - Leviathan").copies_a_card());
        assert!(token("Fountainport Charmer", "Creature - Frog Bard").copies_a_card());
    }

    #[test]
    fn arena_symbols() {
        for (arena, ours) in [
            ("{o2oG}, {oT}: Draw a card.", "{2}{G}, {T}: Draw a card."),
            ("{oXo(B/G)}", "{X}{B/G}"),
            ("{o1o(W/P)o(W/P)}", "{1}{W/P}{W/P}"),
            ("{oSioSi}", "{S}{S}"),
            ("Kicker {o1oR}", "Kicker {1}{R}"),
            ("no symbols { here }", "no symbols { here }"),
            ("{o2", "{o2"),
        ] {
            assert_eq!(symbols(arena), ours);
        }
    }

    #[test]
    fn the_two_lists_are_told_apart_by_their_headers() {
        let cards = "id,expansion,name,rarity,color_identity,mana_value,types,is_booster\n\
                     7,ABC,\"Bear, the Large\",common,G,2,Creature - Bear,True\n\
                     8,TABC,Bear,token,G,0,Creature - Bear,False\n";
        let Some(Ids::Cards(m)) = read(cards.as_bytes()).unwrap() else {
            panic!("not read as a list of cards")
        };
        assert_eq!(
            (m[&7].name.as_str(), m[&7].token),
            ("Bear, the Large", false)
        );
        assert_eq!((m[&8].set.as_str(), m[&8].token), ("tabc", true));
        assert_eq!(m[&8].types, "Creature - Bear");
        let abilities = "id,text\n8,Flying\n17,None\n900,\"{oT}: Add {oG}, or\nnot.\"\n";
        let Some(Ids::Abilities(m)) = read(abilities.as_bytes()).unwrap() else {
            panic!("not read as a list of abilities")
        };
        assert_eq!(m.keys().copied().collect::<Vec<_>>(), [8, 900]);
        assert_eq!(m[&900], "{T}: Add {G}, or\nnot.");
        for other in [
            "",
            "7\tLarge Bear\tabc\n",
            "{\"7\": \"Large Bear\"}",
            "id,x\n",
        ] {
            assert_eq!(read(other.as_bytes()).unwrap(), None, "{other:?}");
        }
    }
}
