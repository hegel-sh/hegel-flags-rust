//! Configuration failures are detected before a flag can serve traffic.
macro_rules! errors {
    ($name:ident, $($variant:ident => $message:literal),+ $(,)?) => {
        #[doc = concat!("Validation errors reported as ", stringify!($name), ".")]
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum $name {
            $(#[doc = $message] $variant),+
        }
        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(match self { $(Self::$variant => $message),+ })
            }
        }
        impl std::error::Error for $name {}
    };
}
errors!(InvalidContext,
    Key => "Provide a nonblank context key of at most 256 characters.",
    Attribute => "Invalid attribute name."
);
errors!(InvalidFlag,

    Key => "Invalid flag key.",
    Environment => "Invalid environment key.",
    Salt => "Expected a 16-character lowercase Crockford salt.",

    Number => "Numbers must be finite.",
    Variations => "Provide distinct variations of the declared kind.",
    Size => "JSON variation exceeds 8192 bytes.",

    Index => "Unknown variation.",
    Rules => "Expected at most 50 rules with distinct IDs.",
    RuleId => "Invalid rule ID.",

    Clause => "Invalid clause operands.",
    Rule => "A rule needs 1–10 clauses and at most 500 operands.",

    Weight => "Weight exceeds 100000.",
    Rollout => "Use distinct variations with weights totaling 100000.",
    Unsupported => "Unknown operator or serve."
);
