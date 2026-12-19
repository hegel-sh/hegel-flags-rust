//! Rules combine nonempty clauses over homogeneous primitive operands.
use crate::*;
macro_rules! operators {
    ($($name:ident => $s:literal),*) => {
        /// Supported comparisons.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Operator {
            $(#[doc = concat!("Wire operator: ", $s)] $name),*
        }
        impl Operator {
            /// Parse a wire operator, preserving forward compatibility.
            pub fn parse(s: &str) -> Result<Self, InvalidFlag> {
                match s {
                    $($s => Ok(Self::$name),)*
                    _ => Err(InvalidFlag::Unsupported)
                }
            }
            /// Canonical wire spelling.
            pub fn as_str(self) -> &'static str {
                match self { $(Self::$name => $s),* }
            }
        }
    };
}
operators!(
    In => "in", NotIn => "not_in", StartsWith => "starts_with",
    EndsWith => "ends_with", Contains => "contains", Lt => "lt",
    Lte => "lte", Gt => "gt", Gte => "gte"
);
/// Comparison against one context attribute.
#[derive(Clone, Debug, PartialEq)]
pub struct Clause {
    pub(crate) attribute: AttributeName,
    pub(crate) op: Operator,
    pub(crate) values: Vec<Value>,
}
impl Clause {
    /// Enforce operator-specific input types.
    pub fn new(
        attribute: AttributeName,
        op: Operator,
        values: Vec<Value>,
    ) -> Result<Self, InvalidFlag> {
        use Operator::*;
        let kind = values.first().ok_or(InvalidFlag::Clause)?.kind();
        let valid = match op {
            In | NotIn => matches!(
                kind,
                ValueKind::String | ValueKind::Number | ValueKind::Bool
            ),
            StartsWith | EndsWith | Contains => kind == ValueKind::String,
            _ => kind == ValueKind::Number,
        };
        if !valid
            || values.len() > 100
            || values
                .iter()
                .any(|v| v.kind() != kind || v.encoded_len().is_err())
        {
            return Err(InvalidFlag::Clause);
        }
        Ok(Self {
            attribute,
            op,
            values,
        })
    }
}
/// Ordered targeting decision.
#[derive(Clone, Debug, PartialEq)]
pub struct Rule {
    pub(crate) id: RuleId,
    pub(crate) clauses: Vec<Clause>,
    pub(crate) serve: Serve,
}
impl Rule {
    /// Enforce clause and total operand limits.
    pub fn new(id: RuleId, clauses: Vec<Clause>, serve: Serve) -> Result<Self, InvalidFlag> {
        if !(1..=10).contains(&clauses.len())
            || clauses.iter().map(|c| c.values.len()).sum::<usize>() > 500
        {
            return Err(InvalidFlag::Rule);
        }
        Ok(Self { id, clauses, serve })
    }
}
impl Clause {
    /// Missing and incompatible attributes never satisfy a comparison.
    pub fn matches(&self, ctx: &Context) -> bool {
        let Some(value) = ctx.attribute(&self.attribute) else {
            return false;
        };
        let values = match value {
            Value::Array(items) => items.as_slice(),
            other => std::slice::from_ref(other),
        };
        let mut compatible = values
            .iter()
            .filter(|v| self.values.first().is_some_and(|x| x.kind() == v.kind()));
        if self.op == Operator::NotIn {
            let mut found = false;
            for v in compatible {
                found = true;
                if self.values.contains(v) {
                    return false;
                }
            }
            return found;
        }
        compatible.any(|v| {
            self.values.iter().any(|x| match (self.op, v, x) {
                (Operator::In, a, b) => a == b,
                (Operator::StartsWith, Value::String(a), Value::String(b)) => a.starts_with(b),
                (Operator::EndsWith, Value::String(a), Value::String(b)) => a.ends_with(b),
                (Operator::Contains, Value::String(a), Value::String(b)) => a.contains(b),
                (op, Value::Number(a), Value::Number(b)) => match op {
                    Operator::Lt => a < b,
                    Operator::Lte => a <= b,
                    Operator::Gt => a > b,
                    Operator::Gte => a >= b,
                    _ => false,
                },
                _ => false,
            })
        })
    }
}
impl Rule {
    /// Require every clause.
    pub fn matches(&self, ctx: &Context) -> bool {
        self.clauses.iter().all(|c| c.matches(ctx))
    }
}
