#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Instruction {
    LocalGet(u32),
    End,
}
