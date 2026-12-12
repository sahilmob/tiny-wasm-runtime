use nom::{IResult, bytes::complete::tag, number::complete::le_u32};

#[derive(Debug, PartialEq, Eq)]
pub struct Module {
    pub magic: String,
    pub version: u32,
}

impl Module {
    fn new(input: &[u8]) -> anyhow::Result<Self> {
        let (_, module) =
            Module::decode(input).map_err(|e| anyhow::anyhow!("Failed to parse wasm: {}", e))?;

        Ok(module)
    }

    fn decode(input: &[u8]) -> IResult<&[u8], Self> {
        let (input, _) = tag(b"\0asm")(input)?;
        let (input, version) = le_u32(input)?;

        assert_eq!(version, 1, "Invalid version");

        let module = Self {
            version,
            ..Default::default()
        };

        Ok((input, module))
    }
}

impl Default for Module {
    fn default() -> Self {
        Self {
            magic: "\0asm".to_string(),
            version: 1,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::Result;

    #[test]
    fn decode_simplest_module() -> Result<()> {
        let wasm = wat::parse_str("(module)")?;
        let module = Module::new(&wasm)?;

        assert_eq!(module, Module::default());

        Ok(())
    }
}
