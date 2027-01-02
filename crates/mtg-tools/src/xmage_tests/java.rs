//! A parser for the part of Java that XMage's tests are written in: classes with fields
//! and methods, and method bodies of declarations, calls, loops and conditions. It knows
//! nothing of Magic or of XMage; `translate.rs` interprets what it returns.
//!
//! Method bodies are kept as tokens and parsed when they're interpreted, so a construct
//! this parser doesn't know stops only the tests that use it.

use std::rc::Rc;

#[derive(Clone, Debug, PartialEq)]
pub enum Tok {
    Ident(String),
    Str(String),
    Char(char),
    Int(i64),
    /// A floating-point literal (its text).
    Float(String),
    /// Punctuation and operators (`->`, `::`, `==`, `(`, ...).
    P(&'static str),
}

const PUNCT: &[&str] = &[
    ">>>=", "<<=", ">>=", "...", "->", "::", "++", "--", "&&", "||", "==", "!=", "<=", ">=", "+=",
    "-=", "*=", "/=", "&=", "|=", "^=", "%=", "(", ")", "{", "}", "[", "]", ";", ",", ".", "@",
    "=", ">", "<", "!", "~", "?", ":", "+", "-", "*", "/", "&", "|", "^", "%",
];

/// Splits Java source into tokens, without comments.
pub fn lex(src: &str) -> Result<Vec<Tok>, String> {
    let b: Vec<char> = src.chars().collect();
    let mut i = 0;
    let mut out = Vec::new();
    while i < b.len() {
        let c = b[i];
        if c.is_whitespace() || c == '\u{feff}' {
            i += 1;
        } else if c == '/' && b.get(i + 1) == Some(&'/') {
            while i < b.len() && b[i] != '\n' {
                i += 1;
            }
        } else if c == '/' && b.get(i + 1) == Some(&'*') {
            i += 2;
            while i + 1 < b.len() && !(b[i] == '*' && b[i + 1] == '/') {
                i += 1;
            }
            i += 2;
        } else if c == '"' {
            if b.get(i + 1) == Some(&'"') && b.get(i + 2) == Some(&'"') {
                return Err("a text block".into());
            }
            let (s, n) = quoted(&b, i + 1, '"')?;
            out.push(Tok::Str(s));
            i = n;
        } else if c == '\'' {
            let (s, n) = quoted(&b, i + 1, '\'')?;
            out.push(Tok::Char(s.chars().next().unwrap_or(' ')));
            i = n;
        } else if c.is_ascii_digit() {
            let start = i;
            while i < b.len()
                && (b[i].is_ascii_alphanumeric()
                    || b[i] == '_'
                    || (b[i] == '.' && b.get(i + 1).is_some_and(|d| d.is_ascii_digit())))
            {
                i += 1;
            }
            let s: String = b[start..i].iter().filter(|c| **c != '_').collect();
            let t = s.trim_end_matches(['L', 'l']);
            let n = match t.strip_prefix("0x") {
                Some(h) => i64::from_str_radix(h, 16).ok(),
                None => t.parse().ok(),
            };
            out.push(match n {
                Some(n) => Tok::Int(n),
                None => Tok::Float(s),
            });
        } else if c.is_alphabetic() || c == '_' || c == '$' {
            let start = i;
            while i < b.len() && (b[i].is_alphanumeric() || b[i] == '_' || b[i] == '$') {
                i += 1;
            }
            out.push(Tok::Ident(b[start..i].iter().collect()));
        } else {
            let p = PUNCT.iter().find(|p| {
                p.chars()
                    .enumerate()
                    .all(|(k, ch)| b.get(i + k) == Some(&ch))
            });
            match p {
                Some(p) => {
                    out.push(Tok::P(p));
                    i += p.len();
                }
                None => return Err(format!("the character {c:?}")),
            }
        }
    }
    Ok(out)
}

fn quoted(b: &[char], mut i: usize, end: char) -> Result<(String, usize), String> {
    let mut s = String::new();
    while i < b.len() && b[i] != end {
        if b[i] == '\n' {
            return Err("an unterminated literal".into());
        }
        if b[i] == '\\' {
            i += 1;
            match b.get(i) {
                Some('n') => s.push('\n'),
                Some('t') => s.push('\t'),
                Some('r') => s.push('\r'),
                Some('u') => {
                    let h: String = b.iter().skip(i + 1).take(4).collect();
                    let c = u32::from_str_radix(&h, 16).ok().and_then(char::from_u32);
                    s.push(c.ok_or("a bad unicode escape")?);
                    i += 4;
                }
                Some(c) => s.push(*c),
                None => return Err("an unterminated literal".into()),
            }
        } else {
            s.push(b[i]);
        }
        i += 1;
    }
    if i >= b.len() {
        return Err("an unterminated literal".into());
    }
    Ok((s, i + 1))
}

#[derive(Clone, Debug)]
pub enum Expr {
    Int(i64),
    Float(String),
    Str(String),
    Char(char),
    Bool(bool),
    Null,
    Name(String),
    /// `a.b`
    Field(Box<Expr>, String),
    /// `recv.name(args)` or `name(args)`.
    Call(Option<Box<Expr>>, String, Vec<Expr>),
    /// `new C(args)`, and whether it has a class body.
    New(String, Vec<Expr>, bool),
    /// `new T[] {..}` or `{..}`.
    Array(Vec<Expr>),
    /// `new T[n]`
    NewArray(Box<Expr>),
    Index(Box<Expr>, Box<Expr>),
    Unary(&'static str, Box<Expr>),
    /// `x++` and the like.
    Postfix(&'static str, Box<Expr>),
    Binary(&'static str, Box<Expr>, Box<Expr>),
    Assign(&'static str, Box<Expr>, Box<Expr>),
    Cond(Box<Expr>, Box<Expr>, Box<Expr>),
    Cast(String, Box<Expr>),
    InstanceOf(Box<Expr>, String),
    Lambda(Vec<String>, Rc<LambdaBody>),
    /// `X::y`
    MethodRef(Box<Expr>, String),
}

#[derive(Clone, Debug)]
pub enum LambdaBody {
    Expr(Expr),
    Block(Vec<Stmt>),
}

#[derive(Clone, Debug)]
pub enum Stmt {
    Block(Vec<Stmt>),
    /// Type and the variables declared, with their initial values.
    Local(String, Vec<(String, Option<Expr>)>),
    Expr(Expr),
    If(Expr, Box<Stmt>, Option<Box<Stmt>>),
    For(Vec<Stmt>, Option<Expr>, Vec<Expr>, Box<Stmt>),
    ForEach(String, Expr, Box<Stmt>),
    While(Expr, Box<Stmt>),
    Return(Option<Expr>),
    Break,
    Continue,
    Throw(Expr),
    /// Body, catch clauses (exception types, body), finally.
    /// The block, each `catch` with the exception's type and name, and `finally`.
    Try(Vec<Stmt>, Vec<(String, String, Vec<Stmt>)>, Vec<Stmt>),
    Switch(Expr, Vec<(Option<Expr>, Vec<Stmt>)>),
    Assert(Expr),
    Empty,
}

#[derive(Clone, Debug)]
pub struct Annotation {
    pub name: String,
    /// The tokens between its parentheses, as text.
    pub args: String,
}

#[derive(Clone, Debug)]
pub struct Method {
    pub name: String,
    pub annotations: Vec<Annotation>,
    /// (type, name); the last one's type ends in `...` if it's variable.
    pub params: Vec<(String, String)>,
    pub is_static: bool,
    pub is_abstract: bool,
    /// A body whose tokens are parsed by [`parse_body`].
    pub body: Rc<Vec<Tok>>,
}

#[derive(Clone, Debug)]
pub struct Field {
    pub name: String,
    pub ty: String,
    pub is_static: bool,
    /// The tokens of the initial value.
    pub init: Option<Rc<Vec<Tok>>>,
}

#[derive(Clone, Debug, Default)]
pub struct Class {
    pub name: String,
    pub extends: Option<String>,
    pub annotations: Vec<Annotation>,
    pub is_abstract: bool,
    pub fields: Vec<Field>,
    pub methods: Vec<Method>,
    pub constructors: Vec<Method>,
    pub nested: Vec<Class>,
}

/// The classes a source file declares.
pub fn parse_file(src: &str) -> Result<Vec<Class>, String> {
    let toks = lex(src)?;
    let mut p = Parser { t: &toks, i: 0 };
    let mut out = Vec::new();
    while !p.done() {
        if p.is_ident("package") || p.is_ident("import") {
            while !p.done() && !p.eat(";") {
                p.i += 1;
            }
            continue;
        }
        if p.eat(";") {
            continue;
        }
        let (ann, mods) = p.modifiers()?;
        out.push(p.type_decl(ann, &mods)?);
    }
    Ok(out)
}

/// The statements of a method body.
pub fn parse_body(toks: &[Tok]) -> Result<Vec<Stmt>, String> {
    let mut p = Parser { t: toks, i: 0 };
    let mut out = Vec::new();
    while !p.done() {
        out.push(p.stmt()?);
    }
    Ok(out)
}

/// One expression (a field's initial value).
pub fn parse_expr(toks: &[Tok]) -> Result<Expr, String> {
    let mut p = Parser { t: toks, i: 0 };
    let e = if p.at("{") { p.array()? } else { p.expr()? };
    if p.done() {
        Ok(e)
    } else {
        Err(p.unexpected())
    }
}

struct Parser<'a> {
    t: &'a [Tok],
    i: usize,
}

const MODIFIERS: &[&str] = &[
    "public",
    "protected",
    "private",
    "static",
    "final",
    "abstract",
    "synchronized",
    "default",
    "transient",
    "volatile",
    "native",
    "strictfp",
];

impl Parser<'_> {
    fn done(&self) -> bool {
        self.i >= self.t.len()
    }
    fn at(&self, p: &str) -> bool {
        self.at_n(0, p)
    }
    fn at_n(&self, n: usize, p: &str) -> bool {
        matches!(self.t.get(self.i + n), Some(Tok::P(q)) if *q == p)
    }
    fn is_ident(&self, s: &str) -> bool {
        matches!(self.t.get(self.i), Some(Tok::Ident(q)) if q == s)
    }
    fn eat(&mut self, p: &str) -> bool {
        let r = self.at(p);
        if r {
            self.i += 1;
        }
        r
    }
    fn eat_ident(&mut self, s: &str) -> bool {
        let r = self.is_ident(s);
        if r {
            self.i += 1;
        }
        r
    }
    fn expect(&mut self, p: &str) -> Result<(), String> {
        if self.eat(p) {
            Ok(())
        } else {
            Err(format!("{} where `{p}` was expected", self.unexpected()))
        }
    }
    fn unexpected(&self) -> String {
        match self.t.get(self.i) {
            None => "the end of the source".into(),
            Some(Tok::Ident(s)) => format!("`{s}`"),
            Some(Tok::P(s)) => format!("`{s}`"),
            Some(_) => "a literal".into(),
        }
    }
    fn ident(&mut self) -> Result<String, String> {
        match self.t.get(self.i) {
            Some(Tok::Ident(s)) => {
                self.i += 1;
                Ok(s.clone())
            }
            _ => Err(format!("{} where a name was expected", self.unexpected())),
        }
    }

    /// The tokens up to the bracket closing the one just passed (which is passed too).
    fn balanced(&mut self, open: &str, close: &str) -> Result<Vec<Tok>, String> {
        let start = self.i;
        let mut depth = 1;
        while !self.done() {
            if self.at(open) {
                depth += 1;
            } else if self.at(close) {
                depth -= 1;
                if depth == 0 {
                    let v = self.t[start..self.i].to_vec();
                    self.i += 1;
                    return Ok(v);
                }
            }
            self.i += 1;
        }
        Err(format!("an unclosed `{open}`"))
    }

    fn annotation(&mut self) -> Result<Annotation, String> {
        self.expect("@")?;
        let mut name = self.ident()?;
        while self.eat(".") {
            name = self.ident()?;
        }
        let args = if self.eat("(") {
            self.balanced("(", ")")?
                .iter()
                .map(|t| match t {
                    Tok::Ident(s) => s.clone(),
                    Tok::Str(s) => format!("{s:?}"),
                    Tok::Int(n) => n.to_string(),
                    Tok::P(p) => p.to_string(),
                    _ => String::new(),
                })
                .collect::<Vec<_>>()
                .join(" ")
        } else {
            String::new()
        };
        Ok(Annotation { name, args })
    }

    fn modifiers(&mut self) -> Result<(Vec<Annotation>, Vec<String>), String> {
        let mut ann = Vec::new();
        let mut mods = Vec::new();
        loop {
            if self.at("@")
                && !matches!(self.t.get(self.i + 1), Some(Tok::Ident(s)) if s == "interface")
            {
                ann.push(self.annotation()?);
            } else if let Some(Tok::Ident(s)) = self.t.get(self.i) {
                if MODIFIERS.contains(&s.as_str()) {
                    mods.push(s.clone());
                    self.i += 1;
                } else {
                    return Ok((ann, mods));
                }
            } else {
                return Ok((ann, mods));
            }
        }
    }

    fn type_decl(
        &mut self,
        annotations: Vec<Annotation>,
        mods: &[String],
    ) -> Result<Class, String> {
        self.eat("@");
        let kind = self.ident()?;
        if !["class", "interface", "enum"].contains(&kind.as_str()) {
            return Err(format!("`{kind}` where a class was expected"));
        }
        let mut c = Class {
            name: self.ident()?,
            annotations,
            is_abstract: kind != "class" || mods.iter().any(|m| m == "abstract"),
            ..Default::default()
        };
        if self.at("<") {
            self.type_args()?;
        }
        if self.eat_ident("extends") {
            c.extends = Some(self.ty()?);
        }
        while !self.done() && !self.at("{") {
            self.i += 1;
        }
        self.expect("{")?;
        if kind == "enum" {
            // The constants and members of an enum aren't read.
            self.balanced("{", "}")?;
            return Ok(c);
        }
        while !self.eat("}") {
            if self.done() {
                return Err("an unclosed class".into());
            }
            if self.eat(";") {
                continue;
            }
            let (ann, mods) = self.modifiers()?;
            let is_static = mods.iter().any(|m| m == "static");
            if self.eat("{") {
                // An initializer block, kept as a constructor nobody names.
                let body = self.balanced("{", "}")?;
                c.constructors.push(Method {
                    name: "{}".into(),
                    annotations: ann,
                    params: vec![],
                    is_static,
                    is_abstract: false,
                    body: Rc::new(body),
                });
                continue;
            }
            if self.is_ident("class")
                || self.is_ident("interface")
                || self.is_ident("enum")
                || self.at("@")
            {
                c.nested.push(self.type_decl(ann, &mods)?);
                continue;
            }
            if self.at("<") {
                self.type_args()?;
            }
            // A constructor: the class's name directly followed by its parameters.
            if self.is_ident(&c.name) && self.at_n(1, "(") {
                self.i += 1;
                let m = self.method_rest(c.name.clone(), ann, is_static)?;
                c.constructors.push(m);
                continue;
            }
            let ty = self.ty()?;
            let name = self.ident()?;
            if self.at("(") {
                let m = self.method_rest(name, ann, is_static)?;
                c.methods.push(m);
                continue;
            }
            // Fields.
            let mut name = name;
            loop {
                while self.eat("[") {
                    self.expect("]")?;
                }
                let init = if self.eat("=") {
                    let start = self.i;
                    let mut depth = 0i32;
                    while !self.done() {
                        match &self.t[self.i] {
                            Tok::P("(" | "{" | "[") => depth += 1,
                            Tok::P(")" | "}" | "]") => depth -= 1,
                            Tok::P(";" | ",") if depth == 0 => break,
                            _ => {}
                        }
                        self.i += 1;
                    }
                    Some(Rc::new(self.t[start..self.i].to_vec()))
                } else {
                    None
                };
                c.fields.push(Field {
                    name,
                    ty: ty.clone(),
                    is_static,
                    init,
                });
                if self.eat(",") {
                    name = self.ident()?;
                } else {
                    self.expect(";")?;
                    break;
                }
            }
        }
        Ok(c)
    }

    fn method_rest(
        &mut self,
        name: String,
        annotations: Vec<Annotation>,
        is_static: bool,
    ) -> Result<Method, String> {
        self.expect("(")?;
        let mut params = Vec::new();
        while !self.eat(")") {
            self.modifiers()?;
            let mut ty = self.ty()?;
            if self.eat("...") {
                ty.push_str("...");
            }
            let n = self.ident()?;
            while self.eat("[") {
                self.expect("]")?;
                ty.push_str("[]");
            }
            params.push((ty, n));
            self.eat(",");
        }
        if self.eat_ident("throws") {
            while !self.at("{") && !self.at(";") && !self.done() {
                self.i += 1;
            }
        }
        let (is_abstract, body) = if self.eat(";") {
            (true, vec![])
        } else {
            self.expect("{")?;
            (false, self.balanced("{", "}")?)
        };
        Ok(Method {
            name,
            annotations,
            params,
            is_static,
            is_abstract,
            body: Rc::new(body),
        })
    }

    /// Passes type arguments (`<..>`).
    fn type_args(&mut self) -> Result<(), String> {
        self.expect("<")?;
        while !self.eat(">") {
            if self.eat("?") || self.eat(",") || self.eat("&") {
                continue;
            }
            if self.eat_ident("extends") || self.eat_ident("super") {
                continue;
            }
            self.ty()?;
        }
        Ok(())
    }

    /// A type, without its arguments (`List<String>` is `List`), with its `[]`.
    fn ty(&mut self) -> Result<String, String> {
        let mut n = self.ident()?;
        loop {
            if self.at("<") {
                self.type_args()?;
            } else if self.at(".") && matches!(self.t.get(self.i + 1), Some(Tok::Ident(_))) {
                self.i += 1;
                n = self.ident()?;
            } else if self.at("[") && self.at_n(1, "]") {
                self.i += 2;
                n.push_str("[]");
            } else {
                return Ok(n);
            }
        }
    }

    /// Whether a local variable declaration starts here.
    fn at_local(&mut self) -> bool {
        let start = self.i;
        let r = self.ty().is_ok()
            && matches!(self.t.get(self.i), Some(Tok::Ident(s)) if s != "instanceof")
            && matches!(
                self.t.get(self.i + 1),
                Some(Tok::P("=" | ";" | "," | ":" | "["))
            );
        self.i = start;
        r
    }

    fn block(&mut self) -> Result<Vec<Stmt>, String> {
        self.expect("{")?;
        let mut out = Vec::new();
        while !self.eat("}") {
            if self.done() {
                return Err("an unclosed block".into());
            }
            out.push(self.stmt()?);
        }
        Ok(out)
    }

    fn local(&mut self) -> Result<Stmt, String> {
        let ty = self.ty()?;
        let mut vars = Vec::new();
        loop {
            let n = self.ident()?;
            while self.eat("[") {
                self.expect("]")?;
            }
            let init = if self.eat("=") {
                Some(if self.at("{") {
                    self.array()?
                } else {
                    self.expr()?
                })
            } else {
                None
            };
            vars.push((n, init));
            if !self.eat(",") {
                return Ok(Stmt::Local(ty, vars));
            }
        }
    }

    fn stmt(&mut self) -> Result<Stmt, String> {
        if self.eat(";") {
            return Ok(Stmt::Empty);
        }
        if self.at("{") {
            return Ok(Stmt::Block(self.block()?));
        }
        if let Some(Tok::Ident(w)) = self.t.get(self.i) {
            match w.as_str() {
                "if" => {
                    self.i += 1;
                    self.expect("(")?;
                    let c = self.expr()?;
                    self.expect(")")?;
                    let a = Box::new(self.stmt()?);
                    let b = if self.eat_ident("else") {
                        Some(Box::new(self.stmt()?))
                    } else {
                        None
                    };
                    return Ok(Stmt::If(c, a, b));
                }
                "for" => return self.for_stmt(),
                "while" => {
                    self.i += 1;
                    self.expect("(")?;
                    let c = self.expr()?;
                    self.expect(")")?;
                    return Ok(Stmt::While(c, Box::new(self.stmt()?)));
                }
                "return" => {
                    self.i += 1;
                    let e = if self.at(";") {
                        None
                    } else {
                        Some(self.expr()?)
                    };
                    self.expect(";")?;
                    return Ok(Stmt::Return(e));
                }
                "break" | "continue" => {
                    let b = w == "break";
                    self.i += 1;
                    if !self.eat(";") {
                        return Err("a labelled jump".into());
                    }
                    return Ok(if b { Stmt::Break } else { Stmt::Continue });
                }
                "throw" => {
                    self.i += 1;
                    let e = self.expr()?;
                    self.expect(";")?;
                    return Ok(Stmt::Throw(e));
                }
                "try" => {
                    self.i += 1;
                    if self.at("(") {
                        return Err("a try with resources".into());
                    }
                    let body = self.block()?;
                    let mut catches = Vec::new();
                    while self.eat_ident("catch") {
                        self.expect("(")?;
                        self.modifiers()?;
                        let mut ty = self.ty()?;
                        while self.eat("|") {
                            ty = format!("{ty}|{}", self.ty()?);
                        }
                        let name = self.ident()?;
                        self.expect(")")?;
                        catches.push((ty, name, self.block()?));
                    }
                    let fin = if self.eat_ident("finally") {
                        self.block()?
                    } else {
                        vec![]
                    };
                    return Ok(Stmt::Try(body, catches, fin));
                }
                "switch" => return self.switch(),
                // `assert x.isEmpty();`, `assert a == b : "what";`
                "assert" => {
                    self.i += 1;
                    let e = self.expr()?;
                    if self.eat(":") {
                        self.expr()?;
                    }
                    self.expect(";")?;
                    return Ok(Stmt::Assert(e));
                }
                // A label (a bare link is one, and a comment); jumps to one aren't known.
                _ if self.at_n(1, ":") && !self.at_n(1, "::") => {
                    self.i += 2;
                    return match self.at("}") {
                        true => Ok(Stmt::Empty),
                        false => self.stmt(),
                    };
                }
                "do" => return Err("a do loop".into()),
                "class" => return Err("a local class".into()),
                "synchronized" => return Err("a synchronized block".into()),
                "final" => {
                    self.i += 1;
                    return self.stmt();
                }
                _ => {}
            }
        }
        if self.at("@") {
            self.annotation()?;
            return self.stmt();
        }
        let s = if self.at_local() {
            self.local()?
        } else {
            Stmt::Expr(self.expr()?)
        };
        self.expect(";")?;
        Ok(s)
    }

    /// `switch (x) { case A: case B: ...; break; default: ... }`: each `case` with the
    /// statements up to the next one (`None`: the default).
    fn switch(&mut self) -> Result<Stmt, String> {
        self.i += 1;
        self.expect("(")?;
        let of = self.expr()?;
        self.expect(")")?;
        self.expect("{")?;
        let mut cases: Vec<(Option<Expr>, Vec<Stmt>)> = Vec::new();
        while !self.eat("}") {
            if self.done() {
                return Err("an unclosed switch".into());
            }
            if self.eat_ident("case") {
                let e = self.expr()?;
                self.expect(":")?;
                cases.push((Some(e), vec![]));
            } else if self.is_ident("default") {
                self.i += 1;
                self.expect(":")?;
                cases.push((None, vec![]));
            } else {
                let s = self.stmt()?;
                let (_, v) = cases
                    .last_mut()
                    .ok_or("a statement before the first case")?;
                v.push(s);
            }
        }
        Ok(Stmt::Switch(of, cases))
    }

    fn for_stmt(&mut self) -> Result<Stmt, String> {
        self.i += 1;
        self.expect("(")?;
        self.modifiers()?;
        let mut init = Vec::new();
        if self.at_local() {
            // `for (T x : xs)`
            let start = self.i;
            self.ty()?;
            let n = self.ident()?;
            if self.eat(":") {
                let e = self.expr()?;
                self.expect(")")?;
                return Ok(Stmt::ForEach(n, e, Box::new(self.stmt()?)));
            }
            self.i = start;
            init.push(self.local()?);
        } else {
            while !self.at(";") {
                init.push(Stmt::Expr(self.expr()?));
                self.eat(",");
            }
        }
        self.expect(";")?;
        let cond = if self.at(";") {
            None
        } else {
            Some(self.expr()?)
        };
        self.expect(";")?;
        let mut step = Vec::new();
        while !self.at(")") {
            step.push(self.expr()?);
            self.eat(",");
        }
        self.expect(")")?;
        Ok(Stmt::For(init, cond, step, Box::new(self.stmt()?)))
    }

    fn array(&mut self) -> Result<Expr, String> {
        self.expect("{")?;
        let mut v = Vec::new();
        while !self.eat("}") {
            v.push(if self.at("{") {
                self.array()?
            } else {
                self.expr()?
            });
            if !self.eat(",") {
                self.expect("}")?;
                break;
            }
        }
        Ok(Expr::Array(v))
    }

    fn args(&mut self) -> Result<Vec<Expr>, String> {
        self.expect("(")?;
        let mut v = Vec::new();
        while !self.eat(")") {
            v.push(self.expr()?);
            if !self.eat(",") {
                self.expect(")")?;
                break;
            }
        }
        Ok(v)
    }

    fn expr(&mut self) -> Result<Expr, String> {
        if let Some(l) = self.lambda()? {
            return Ok(l);
        }
        let lhs = self.binary(0)?;
        if self.eat("?") {
            let a = self.expr()?;
            self.expect(":")?;
            let b = self.expr()?;
            return Ok(Expr::Cond(Box::new(lhs), Box::new(a), Box::new(b)));
        }
        for op in ["=", "+=", "-=", "*=", "/=", "|=", "&=", "%="] {
            if self.eat(op) {
                let r = self.expr()?;
                return Ok(Expr::Assign(op, Box::new(lhs), Box::new(r)));
            }
        }
        Ok(lhs)
    }

    fn lambda(&mut self) -> Result<Option<Expr>, String> {
        let start = self.i;
        let mut params = Vec::new();
        if matches!(self.t.get(self.i), Some(Tok::Ident(_))) && self.at_n(1, "->") {
            params.push(self.ident()?);
        } else if self.eat("(") {
            // `(a, b) ->` or `(T a, U b) ->`
            let ok = loop {
                if self.eat(")") {
                    break self.at("->");
                }
                let Ok(first) = self.ty() else { break false };
                let name = match self.t.get(self.i) {
                    Some(Tok::Ident(_)) => self.ident()?,
                    _ => first,
                };
                params.push(name);
                if !self.eat(",") && !self.at(")") {
                    break false;
                }
            };
            if !ok {
                self.i = start;
                return Ok(None);
            }
        } else {
            return Ok(None);
        }
        self.expect("->")?;
        let body = if self.at("{") {
            LambdaBody::Block(self.block()?)
        } else {
            LambdaBody::Expr(self.expr()?)
        };
        Ok(Some(Expr::Lambda(params, Rc::new(body))))
    }

    fn binary(&mut self, min: u8) -> Result<Expr, String> {
        let mut lhs = self.unary()?;
        loop {
            if min <= 7 && self.eat_ident("instanceof") {
                let t = self.ty()?;
                lhs = Expr::InstanceOf(Box::new(lhs), t);
                continue;
            }
            let Some(Tok::P(op)) = self.t.get(self.i) else {
                return Ok(lhs);
            };
            let prec = match *op {
                "||" => 1,
                "&&" => 2,
                "|" => 3,
                "^" => 4,
                "&" => 5,
                "==" | "!=" => 6,
                "<" | ">" | "<=" | ">=" => 7,
                "+" | "-" => 9,
                "*" | "/" | "%" => 10,
                _ => return Ok(lhs),
            };
            if prec < min.max(1) {
                return Ok(lhs);
            }
            let op = *op;
            self.i += 1;
            let rhs = self.binary(prec + 1)?;
            lhs = Expr::Binary(op, Box::new(lhs), Box::new(rhs));
        }
    }

    fn unary(&mut self) -> Result<Expr, String> {
        for op in ["!", "-", "+", "++", "--", "~"] {
            if self.eat(op) {
                return Ok(Expr::Unary(op, Box::new(self.unary()?)));
            }
        }
        // A cast: `(Type) operand`.
        if self.at("(") {
            let start = self.i;
            self.i += 1;
            if let Ok(t) = self.ty() {
                if self.eat(")") {
                    let primitive = matches!(t.as_str(), "int" | "long" | "double" | "boolean");
                    let operand = matches!(
                        self.t.get(self.i),
                        Some(Tok::Ident(_) | Tok::Str(_) | Tok::Int(_) | Tok::P("(" | "!"))
                    ) && !self.is_ident("instanceof");
                    if operand || primitive {
                        let e = match self.lambda()? {
                            Some(l) => l,
                            None => self.unary()?,
                        };
                        return Ok(Expr::Cast(t, Box::new(e)));
                    }
                }
            }
            self.i = start;
        }
        self.postfix()
    }

    fn postfix(&mut self) -> Result<Expr, String> {
        let mut e = self.primary()?;
        loop {
            if self.eat(".") {
                if self.at("<") {
                    self.type_args()?;
                }
                let n = self.ident()?;
                e = if self.at("(") {
                    let a = self.args()?;
                    Expr::Call(Some(Box::new(e)), n, a)
                } else {
                    Expr::Field(Box::new(e), n)
                };
            } else if self.eat("[") {
                if self.eat("]") {
                    // `String[]::new` and `Foo[].class`
                    continue;
                }
                let ix = self.expr()?;
                self.expect("]")?;
                e = Expr::Index(Box::new(e), Box::new(ix));
            } else if self.eat("::") {
                let n = self.ident()?;
                e = Expr::MethodRef(Box::new(e), n);
            } else if self.eat("++") {
                e = Expr::Postfix("++", Box::new(e));
            } else if self.eat("--") {
                e = Expr::Postfix("--", Box::new(e));
            } else {
                return Ok(e);
            }
        }
    }

    fn primary(&mut self) -> Result<Expr, String> {
        let Some(t) = self.t.get(self.i) else {
            return Err(self.unexpected());
        };
        match t {
            Tok::Int(n) => {
                self.i += 1;
                Ok(Expr::Int(*n))
            }
            Tok::Float(s) => {
                self.i += 1;
                Ok(Expr::Float(s.clone()))
            }
            Tok::Str(s) => {
                self.i += 1;
                Ok(Expr::Str(s.clone()))
            }
            Tok::Char(c) => {
                self.i += 1;
                Ok(Expr::Char(*c))
            }
            Tok::P("(") => {
                self.i += 1;
                let e = self.expr()?;
                self.expect(")")?;
                Ok(e)
            }
            Tok::Ident(s) => match s.as_str() {
                "true" | "false" => {
                    self.i += 1;
                    Ok(Expr::Bool(s == "true"))
                }
                "null" => {
                    self.i += 1;
                    Ok(Expr::Null)
                }
                "new" => {
                    self.i += 1;
                    self.creation()
                }
                "switch" => Err("a switch".into()),
                _ => {
                    self.i += 1;
                    if self.at("(") {
                        let a = self.args()?;
                        Ok(Expr::Call(None, s.clone(), a))
                    } else {
                        Ok(Expr::Name(s.clone()))
                    }
                }
            },
            _ => Err(self.unexpected()),
        }
    }

    fn creation(&mut self) -> Result<Expr, String> {
        let mut n = self.ident()?;
        while self.eat(".") {
            n = self.ident()?;
        }
        if self.at("<") {
            self.type_args()?;
        }
        if self.eat("[") {
            if self.eat("]") {
                while self.eat("[") {
                    self.expect("]")?;
                }
                return self.array();
            }
            let e = self.expr()?;
            self.expect("]")?;
            return Ok(Expr::NewArray(Box::new(e)));
        }
        let a = self.args()?;
        let body = self.eat("{");
        if body {
            self.balanced("{", "}")?;
        }
        Ok(Expr::New(n, a, body))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_class_with_fields_helpers_and_an_ignored_test() {
        let src = r#"
            package a.b;
            import x.y.Z;
            /** A comment with a "quote". */
            @SuppressWarnings("unused")
            public class SampleTest extends Base<Foo> {
                private static final String CARD = "A" + "B", OTHER = "C\"D";
                private int[] xs = {1, 2};
                @Before public void setUp() { }
                @Ignore("why") @Test
                public void first() throws GameException {
                    for (int i = 0; i < 3; i++) { go(i, CARD); }
                }
                private void go(int n, String... names) { run(n > 1 ? "x" : names[0]); }
                static class Inner { }
            }
        "#;
        let cs = parse_file(src).unwrap();
        assert_eq!(cs.len(), 1);
        let c = &cs[0];
        assert_eq!(
            (c.name.as_str(), c.extends.as_deref()),
            ("SampleTest", Some("Base"))
        );
        assert_eq!(c.fields.len(), 3);
        assert!(c.fields[0].is_static && !c.fields[2].is_static);
        assert_eq!(c.methods.len(), 3);
        assert_eq!(c.methods[1].annotations[0].name, "Ignore");
        assert_eq!(c.methods[2].params[1], ("String...".into(), "names".into()));
        assert_eq!(c.nested[0].name, "Inner");
        let body = parse_body(&c.methods[1].body).unwrap();
        assert!(matches!(&body[0], Stmt::For(i, Some(_), s, _) if i.len() == 1 && s.len() == 1));
    }

    #[test]
    fn expressions() {
        let p = |s: &str| parse_expr(&lex(s).unwrap()).unwrap();
        assert!(
            matches!(p("1 + 2 * 3"), Expr::Binary("+", _, r) if matches!(*r, Expr::Binary("*", ..)))
        );
        assert!(matches!(p("(int) xs.size()"), Expr::Cast(t, _) if t == "int"));
        assert!(matches!(p("(a) + b"), Expr::Binary("+", ..)));
        assert!(
            matches!(p("(info, player, game) -> { go(1); }"), Expr::Lambda(v, _) if v.len() == 3)
        );
        assert!(matches!(p("x -> x.isFoo()"), Expr::Lambda(v, _) if v.len() == 1));
        assert!(matches!(p("a.b.C.of(1).get(0)"), Expr::Call(Some(_), n, _) if n == "get"));
        assert!(matches!(p("new Foo<>(1) { int x; }"), Expr::New(_, a, true) if a.len() == 1));
        assert!(matches!(p("a == b ? c : d"), Expr::Cond(..)));
        assert!(matches!(p("Foo::new"), Expr::MethodRef(..)));
    }

    #[test]
    fn what_it_does_not_know_is_an_error_not_a_guess() {
        let b = |s: &str| parse_body(&lex(s).unwrap());
        assert!(b("switch (x) { case 1 -> go(); }").is_err());
        assert!(b("outer: for (;;) { break outer; }").is_err());
        assert!(b("go(1)").is_err());
        assert!(lex("\"abc").is_err());
    }

    #[test]
    fn statements_few_tests_use() {
        let b = |s: &str| parse_body(&lex(s).unwrap()).unwrap();
        let v = b("assert x.isEmpty(); assert a == 1 : \"one\"; https://example.com/a\n go();");
        assert!(matches!(
            v.as_slice(),
            [Stmt::Assert(_), Stmt::Assert(_), Stmt::Expr(_), ..]
        ));
        let v = b("switch (x) { case A: case B: go(); break; default: stop(); }");
        let Stmt::Switch(_, cases) = &v[0] else {
            panic!("{v:?}");
        };
        let sizes: Vec<_> = cases.iter().map(|(c, v)| (c.is_some(), v.len())).collect();
        assert_eq!(sizes, [(true, 0), (true, 2), (false, 1)]);
    }
}
