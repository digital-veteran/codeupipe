// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
use crate::key_type::KeyType;

/// What the code shows of the type of an expression. An expression whose type
/// the code does not show has no Shape.
#[derive(Clone, Debug, PartialEq)]
pub enum Shape {
    /// A number that `f64::from` takes with no loss: `f64`, `f32`, or a small integer.
    Number,
    /// An integer in the code, whose type the code around it decides.
    Integer,
    Bool,
    Text,
    /// An `Option` or a `Result` of the shape.
    Maybe(Box<Shape>),
    /// Code that gives no value: `return`, `panic!`.
    Never,
}

// cup: allow-plain a value of the compiler: the type that an expression shows
impl Shape {
    /// The shape of a value of this key type; any value shows none.
    pub fn of_key(key_type: KeyType) -> Option<Shape> {
        match key_type {
            KeyType::Number => Some(Shape::Number),
            KeyType::Bool => Some(Shape::Bool),
            KeyType::Text => Some(Shape::Text),
            KeyType::Any => None,
        }
    }

    /// The type that a write of this shape gives a key.
    pub fn key_type(&self) -> KeyType {
        match self {
            Shape::Number | Shape::Integer => KeyType::Number,
            Shape::Bool => KeyType::Bool,
            Shape::Text => KeyType::Text,
            Shape::Maybe(_) | Shape::Never => KeyType::Any,
        }
    }

    pub fn maybe(self) -> Shape {
        Shape::Maybe(Box::new(self))
    }

    /// What an `Option` or a `Result` holds.
    pub fn inner(self) -> Option<Shape> {
        match self {
            Shape::Maybe(inner) => Some(*inner),
            _ => None,
        }
    }

    pub fn is_number(&self) -> bool {
        matches!(self, Shape::Number | Shape::Integer)
    }

    /// The one shape of two branches, when they have one.
    pub fn join(self, other: Shape) -> Option<Shape> {
        match (self, other) {
            (Shape::Never, shape) | (shape, Shape::Never) => Some(shape),
            (Shape::Maybe(one), Shape::Maybe(two)) => one.join(*two).map(Shape::maybe),
            (one, two) if one == two => Some(one),
            (one, two) if one.is_number() && two.is_number() => Some(Shape::Number),
            _ => None,
        }
    }

    /// The shape that a name bound to this keeps. The type of an integer comes
    /// from each use of the name, so a name shows none.
    pub fn bound(self) -> Option<Shape> {
        match self {
            Shape::Integer | Shape::Never => None,
            Shape::Maybe(inner) => inner.bound().map(Shape::maybe),
            shape => Some(shape),
        }
    }
}
