//! A typed tree of any `Serialize` value: like `serde_json::Value`, but every enum value
//! keeps its type name, so a walk over our compiled abilities can tell an `Effect::Exile`
//! from a `ZoneKind::Exile` (the AST types in `mtg_engine::ability` are `Serialize`).

use serde::ser::{self, Serialize};

#[derive(Clone, Debug)]
pub enum Node {
    Unit,
    Bool(bool),
    Int(i64),
    #[allow(dead_code)]
    Float(f64),
    Str(String),
    Seq(Vec<Node>),
    Map(Vec<(Node, Node)>),
    Struct {
        ty: &'static str,
        fields: Vec<(&'static str, Node)>,
    },
    /// An enum value: its type, its variant and the variant's payload (`Unit`, the newtype
    /// value, a `Seq` of tuple fields, or a `Struct` of named fields).
    Variant {
        ty: &'static str,
        variant: &'static str,
        payload: Box<Node>,
    },
}

impl Node {
    /// The named field of a struct (or of a struct variant's payload).
    pub fn field(&self, name: &str) -> Option<&Node> {
        match self {
            Node::Struct { fields, .. } => fields.iter().find(|(k, _)| *k == name).map(|(_, v)| v),
            Node::Variant { payload, .. } => payload.field(name),
            _ => None,
        }
    }

    /// Visits this node and every node below it, depth first, pre-order. `f` returns
    /// whether to descend into the node's children.
    pub fn walk<'a>(&'a self, f: &mut dyn FnMut(&'a Node) -> bool) {
        if !f(self) {
            return;
        }
        for c in self.children() {
            c.walk(f);
        }
    }

    pub fn children(&self) -> Vec<&Node> {
        match self {
            Node::Seq(v) => v.iter().collect(),
            Node::Map(v) => v.iter().flat_map(|(k, v)| [k, v]).collect(),
            Node::Struct { fields, .. } => fields.iter().map(|(_, v)| v).collect(),
            Node::Variant { payload, .. } => vec![payload],
            _ => vec![],
        }
    }

    pub fn as_int(&self) -> Option<i64> {
        match self {
            Node::Int(i) => Some(*i),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Node::Str(s) => Some(s),
            _ => None,
        }
    }

    pub fn is_variant(&self, ty: &str, variant: &str) -> bool {
        matches!(self, Node::Variant { ty: t, variant: v, .. } if *t == ty && *v == variant)
    }

    /// The enum type and variant, if this is an enum value.
    pub fn variant(&self) -> Option<(&'static str, &'static str)> {
        match self {
            Node::Variant { ty, variant, .. } => Some((ty, variant)),
            _ => None,
        }
    }

    pub fn payload(&self) -> Option<&Node> {
        match self {
            Node::Variant { payload, .. } => Some(payload),
            _ => None,
        }
    }
}

pub fn to_node<T: Serialize + ?Sized>(v: &T) -> Node {
    v.serialize(TreeSer).unwrap_or(Node::Unit)
}

#[derive(Debug)]
pub struct TreeError(String);

impl std::fmt::Display for TreeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for TreeError {}

impl ser::Error for TreeError {
    fn custom<T: std::fmt::Display>(msg: T) -> Self {
        TreeError(msg.to_string())
    }
}

struct TreeSer;

type R = Result<Node, TreeError>;

pub struct SeqSer {
    items: Vec<Node>,
    variant: Option<(&'static str, &'static str)>,
}

pub struct MapSer {
    items: Vec<(Node, Node)>,
    key: Option<Node>,
}

pub struct StructSer {
    ty: &'static str,
    fields: Vec<(&'static str, Node)>,
    variant: Option<&'static str>,
}

impl ser::Serializer for TreeSer {
    type Ok = Node;
    type Error = TreeError;
    type SerializeSeq = SeqSer;
    type SerializeTuple = SeqSer;
    type SerializeTupleStruct = SeqSer;
    type SerializeTupleVariant = SeqSer;
    type SerializeMap = MapSer;
    type SerializeStruct = StructSer;
    type SerializeStructVariant = StructSer;

    fn serialize_bool(self, v: bool) -> R {
        Ok(Node::Bool(v))
    }
    fn serialize_i8(self, v: i8) -> R {
        Ok(Node::Int(v as i64))
    }
    fn serialize_i16(self, v: i16) -> R {
        Ok(Node::Int(v as i64))
    }
    fn serialize_i32(self, v: i32) -> R {
        Ok(Node::Int(v as i64))
    }
    fn serialize_i64(self, v: i64) -> R {
        Ok(Node::Int(v))
    }
    fn serialize_u8(self, v: u8) -> R {
        Ok(Node::Int(v as i64))
    }
    fn serialize_u16(self, v: u16) -> R {
        Ok(Node::Int(v as i64))
    }
    fn serialize_u32(self, v: u32) -> R {
        Ok(Node::Int(v as i64))
    }
    fn serialize_u64(self, v: u64) -> R {
        Ok(Node::Int(v as i64))
    }
    fn serialize_f32(self, v: f32) -> R {
        Ok(Node::Float(v as f64))
    }
    fn serialize_f64(self, v: f64) -> R {
        Ok(Node::Float(v))
    }
    fn serialize_char(self, v: char) -> R {
        Ok(Node::Str(v.to_string()))
    }
    fn serialize_str(self, v: &str) -> R {
        Ok(Node::Str(v.to_string()))
    }
    fn serialize_bytes(self, _v: &[u8]) -> R {
        Ok(Node::Unit)
    }
    fn serialize_none(self) -> R {
        Ok(Node::Unit)
    }
    fn serialize_some<T: ?Sized + Serialize>(self, value: &T) -> R {
        value.serialize(TreeSer)
    }
    fn serialize_unit(self) -> R {
        Ok(Node::Unit)
    }
    fn serialize_unit_struct(self, _name: &'static str) -> R {
        Ok(Node::Unit)
    }
    fn serialize_unit_variant(self, name: &'static str, _i: u32, variant: &'static str) -> R {
        Ok(Node::Variant {
            ty: name,
            variant,
            payload: Box::new(Node::Unit),
        })
    }
    fn serialize_newtype_struct<T: ?Sized + Serialize>(self, _name: &'static str, value: &T) -> R {
        value.serialize(TreeSer)
    }
    fn serialize_newtype_variant<T: ?Sized + Serialize>(
        self,
        name: &'static str,
        _i: u32,
        variant: &'static str,
        value: &T,
    ) -> R {
        Ok(Node::Variant {
            ty: name,
            variant,
            payload: Box::new(value.serialize(TreeSer)?),
        })
    }
    fn serialize_seq(self, len: Option<usize>) -> Result<SeqSer, TreeError> {
        Ok(SeqSer {
            items: Vec::with_capacity(len.unwrap_or(0)),
            variant: None,
        })
    }
    fn serialize_tuple(self, len: usize) -> Result<SeqSer, TreeError> {
        self.serialize_seq(Some(len))
    }
    fn serialize_tuple_struct(self, _name: &'static str, len: usize) -> Result<SeqSer, TreeError> {
        self.serialize_seq(Some(len))
    }
    fn serialize_tuple_variant(
        self,
        name: &'static str,
        _i: u32,
        variant: &'static str,
        len: usize,
    ) -> Result<SeqSer, TreeError> {
        Ok(SeqSer {
            items: Vec::with_capacity(len),
            variant: Some((name, variant)),
        })
    }
    fn serialize_map(self, _len: Option<usize>) -> Result<MapSer, TreeError> {
        Ok(MapSer {
            items: Vec::new(),
            key: None,
        })
    }
    fn serialize_struct(self, name: &'static str, len: usize) -> Result<StructSer, TreeError> {
        Ok(StructSer {
            ty: name,
            fields: Vec::with_capacity(len),
            variant: None,
        })
    }
    fn serialize_struct_variant(
        self,
        name: &'static str,
        _i: u32,
        variant: &'static str,
        len: usize,
    ) -> Result<StructSer, TreeError> {
        Ok(StructSer {
            ty: name,
            fields: Vec::with_capacity(len),
            variant: Some(variant),
        })
    }
}

impl SeqSer {
    fn push<T: ?Sized + Serialize>(&mut self, v: &T) -> Result<(), TreeError> {
        self.items.push(v.serialize(TreeSer)?);
        Ok(())
    }
    fn finish(self) -> R {
        let seq = Node::Seq(self.items);
        Ok(match self.variant {
            Some((ty, variant)) => Node::Variant {
                ty,
                variant,
                payload: Box::new(seq),
            },
            None => seq,
        })
    }
}

impl ser::SerializeSeq for SeqSer {
    type Ok = Node;
    type Error = TreeError;
    fn serialize_element<T: ?Sized + Serialize>(&mut self, v: &T) -> Result<(), TreeError> {
        self.push(v)
    }
    fn end(self) -> R {
        self.finish()
    }
}

impl ser::SerializeTuple for SeqSer {
    type Ok = Node;
    type Error = TreeError;
    fn serialize_element<T: ?Sized + Serialize>(&mut self, v: &T) -> Result<(), TreeError> {
        self.push(v)
    }
    fn end(self) -> R {
        self.finish()
    }
}

impl ser::SerializeTupleStruct for SeqSer {
    type Ok = Node;
    type Error = TreeError;
    fn serialize_field<T: ?Sized + Serialize>(&mut self, v: &T) -> Result<(), TreeError> {
        self.push(v)
    }
    fn end(self) -> R {
        self.finish()
    }
}

impl ser::SerializeTupleVariant for SeqSer {
    type Ok = Node;
    type Error = TreeError;
    fn serialize_field<T: ?Sized + Serialize>(&mut self, v: &T) -> Result<(), TreeError> {
        self.push(v)
    }
    fn end(self) -> R {
        self.finish()
    }
}

impl ser::SerializeMap for MapSer {
    type Ok = Node;
    type Error = TreeError;
    fn serialize_key<T: ?Sized + Serialize>(&mut self, key: &T) -> Result<(), TreeError> {
        self.key = Some(key.serialize(TreeSer)?);
        Ok(())
    }
    fn serialize_value<T: ?Sized + Serialize>(&mut self, v: &T) -> Result<(), TreeError> {
        let k = self.key.take().unwrap_or(Node::Unit);
        self.items.push((k, v.serialize(TreeSer)?));
        Ok(())
    }
    fn end(self) -> R {
        Ok(Node::Map(self.items))
    }
}

impl StructSer {
    fn finish(self) -> R {
        let s = Node::Struct {
            ty: self.ty,
            fields: self.fields,
        };
        Ok(match self.variant {
            Some(variant) => Node::Variant {
                ty: self.ty,
                variant,
                payload: Box::new(s),
            },
            None => s,
        })
    }
}

impl ser::SerializeStruct for StructSer {
    type Ok = Node;
    type Error = TreeError;
    fn serialize_field<T: ?Sized + Serialize>(
        &mut self,
        key: &'static str,
        v: &T,
    ) -> Result<(), TreeError> {
        self.fields.push((key, v.serialize(TreeSer)?));
        Ok(())
    }
    fn end(self) -> R {
        self.finish()
    }
}

impl ser::SerializeStructVariant for StructSer {
    type Ok = Node;
    type Error = TreeError;
    fn serialize_field<T: ?Sized + Serialize>(
        &mut self,
        key: &'static str,
        v: &T,
    ) -> Result<(), TreeError> {
        self.fields.push((key, v.serialize(TreeSer)?));
        Ok(())
    }
    fn end(self) -> R {
        self.finish()
    }
}
