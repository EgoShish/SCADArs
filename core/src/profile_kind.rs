#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProfileKind {
    General,
    Editor,
    Hmi,
    Server,
}