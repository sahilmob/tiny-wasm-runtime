#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Instruction {
    LocalGet(u32),
    End,
    I32Add,
    Call(u32),
}
