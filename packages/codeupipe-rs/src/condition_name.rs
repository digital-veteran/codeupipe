// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
/// How an error names a condition of a step contract.
pub enum ConditionName {
    /// The name of its type. The second of that type in a list is `Name#2`.
    Type(String),
    /// A name that says all, such as `KeyPredicate(price, number)`.
    Whole(String),
}
