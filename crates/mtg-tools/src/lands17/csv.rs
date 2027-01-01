//! A streaming reader for the CSV files 17lands publishes (RFC 4180: fields may be quoted,
//! a quoted field may hold commas, line breaks and doubled quotes).

use std::io::BufRead;

/// Reads records one at a time into the same buffers.
pub struct Reader<R> {
    from: R,
    line: Vec<u8>,
    /// The record's fields, one after the other, and where each ends.
    text: Vec<u8>,
    ends: Vec<usize>,
}

/// One record's fields.
pub struct Record<'a> {
    text: &'a [u8],
    ends: &'a [usize],
}

impl<'a> Record<'a> {
    /// The field at `i`; empty when the record is shorter or the field isn't UTF-8.
    pub fn get(&self, i: usize) -> &'a str {
        let Some(&end) = self.ends.get(i) else {
            return "";
        };
        let start = if i == 0 { 0 } else { self.ends[i - 1] };
        std::str::from_utf8(&self.text[start..end]).unwrap_or("")
    }
    pub fn len(&self) -> usize {
        self.ends.len()
    }
    pub fn iter(&self) -> impl Iterator<Item = &'a str> + '_ {
        (0..self.len()).map(|i| self.get(i))
    }
}

impl<R: BufRead> Reader<R> {
    pub fn new(from: R) -> Self {
        Reader {
            from,
            line: Vec::new(),
            text: Vec::new(),
            ends: Vec::new(),
        }
    }

    /// The next record; `None` at the end. Empty lines are skipped.
    pub fn read(&mut self) -> std::io::Result<Option<Record<'_>>> {
        self.text.clear();
        self.ends.clear();
        let mut quoted = false;
        loop {
            self.line.clear();
            if self.from.read_until(b'\n', &mut self.line)? == 0 {
                if self.text.is_empty() && self.ends.is_empty() {
                    return Ok(None);
                }
                // The file ends inside a quoted field.
                self.ends.push(self.text.len());
                break;
            }
            let mut line: &[u8] = &self.line;
            if !quoted {
                while let [rest @ .., b'\n' | b'\r'] = line {
                    line = rest;
                }
                if line.is_empty() {
                    continue;
                }
            }
            let mut i = 0;
            while i < line.len() {
                let c = line[i];
                match c {
                    b'"' if quoted && line.get(i + 1) == Some(&b'"') => {
                        self.text.push(b'"');
                        i += 1;
                    }
                    b'"' => quoted = !quoted,
                    b',' if !quoted => self.ends.push(self.text.len()),
                    // The line break that ends the record's last line.
                    b'\n' | b'\r' if !quoted => {}
                    _ => self.text.push(c),
                }
                i += 1;
            }
            if !quoted {
                self.ends.push(self.text.len());
                break;
            }
        }
        Ok(Some(Record {
            text: &self.text,
            ends: &self.ends,
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all(text: &str) -> Vec<Vec<String>> {
        let mut r = Reader::new(text.as_bytes());
        let mut out = Vec::new();
        while let Some(rec) = r.read().unwrap() {
            out.push(rec.iter().map(str::to_string).collect());
        }
        out
    }

    #[test]
    fn fields_quotes_and_line_breaks() {
        assert_eq!(
            all("id,text\r\n1,\"Choose one — \n•\"\"A\"\", or\r\n•B\"\r\n\n2,,\n3,x"),
            [
                vec!["id", "text"],
                vec!["1", "Choose one — \n•\"A\", or\r\n•B"],
                vec!["2", "", ""],
                vec!["3", "x"],
            ]
        );
        assert_eq!(all(""), Vec::<Vec<String>>::new());
        assert_eq!(all("a,\"b"), [["a", "b"]], "a file cut off in a quote");
        let mut r = Reader::new("a,b\n".as_bytes());
        let rec = r.read().unwrap().unwrap();
        assert_eq!((rec.len(), rec.get(1), rec.get(2)), (2, "b", ""));
    }
}
