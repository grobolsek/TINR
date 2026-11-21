//! A value whose type is known only at run time: what an event carries now,
//! what data files and expressions produce later.

use std::fmt;

use bevy_ecs::entity::Entity;

use crate::Vec2;

#[derive(Debug, Clone, PartialEq, Default)]
pub enum Value {
    #[default]
    None,
    Bool(bool),
    Num(f64),
    Str(String),
    Vec2(Vec2),
    Entity(Entity),
}

impl Value {
    /// "num", "str", ...: for error messages.
    pub fn type_name(&self) -> &'static str {
        match self {
            Value::None => "none",
            Value::Bool(_) => "bool",
            Value::Num(_) => "num",
            Value::Str(_) => "str",
            Value::Vec2(_) => "vec2",
            Value::Entity(_) => "entity",
        }
    }

    pub fn as_num(&self) -> Option<f64> {
        match self {
            Value::Num(n) => Some(*n),
            _ => None,
        }
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Value::Bool(b) => Some(*b),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Value::Str(s) => Some(s),
            _ => None,
        }
    }

    pub fn as_vec2(&self) -> Option<Vec2> {
        match self {
            Value::Vec2(v) => Some(*v),
            _ => None,
        }
    }

    pub fn as_entity(&self) -> Option<Entity> {
        match self {
            Value::Entity(e) => Some(*e),
            _ => None,
        }
    }
}

impl From<f64> for Value {
    fn from(n: f64) -> Self {
        Value::Num(n)
    }
}

impl From<f32> for Value {
    fn from(n: f32) -> Self {
        Value::Num(n as f64)
    }
}

impl From<i32> for Value {
    fn from(n: i32) -> Self {
        Value::Num(n as f64)
    }
}

impl From<bool> for Value {
    fn from(b: bool) -> Self {
        Value::Bool(b)
    }
}

impl From<&str> for Value {
    fn from(s: &str) -> Self {
        Value::Str(s.to_string())
    }
}

impl From<String> for Value {
    fn from(s: String) -> Self {
        Value::Str(s)
    }
}

impl From<Vec2> for Value {
    fn from(v: Vec2) -> Self {
        Value::Vec2(v)
    }
}

impl From<Entity> for Value {
    fn from(e: Entity) -> Self {
        Value::Entity(e)
    }
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Value::None => f.write_str("none"),
            Value::Bool(b) => write!(f, "{b}"),
            Value::Num(n) => write!(f, "{n}"), // 12.0 prints as "12"
            Value::Str(s) => f.write_str(s),
            Value::Vec2(v) => write!(f, "({}, {})", v.x, v.y),
            Value::Entity(e) => write!(f, "{e}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_convert_and_print() {
        let v = Value::from(12);
        assert_eq!(v.as_num(), Some(12.0));
        assert_eq!(v.as_str(), None); // the wrong type is None, not a panic
        assert_eq!(v.to_string(), "12");
        assert_eq!(Value::from(0.5).to_string(), "0.5");
        assert_eq!(Value::from("fire").to_string(), "fire");
        assert_eq!(Value::from(Vec2::new(1.0, -2.0)).to_string(), "(1, -2)");
        assert_eq!(Value::None.type_name(), "none");
    }
}
