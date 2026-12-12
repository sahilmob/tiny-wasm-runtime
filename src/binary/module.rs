use nom::{
    IResult,
    bytes::complete::{tag, take},
    number::complete::{le_u8, le_u32},
    sequence::pair,
};
use nom_leb128::leb128_u32;
use num_traits::FromPrimitive;

use crate::binary::section::SectionCode;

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

        assert_eq!(version, 1, "invalid version. expected 1 got {}", version);

        let module = Self {
            version,
            ..Default::default()
        };

        let mut remaining = input;

        while !remaining.is_empty() {
            match decode_section_header(remaining) {
                Ok((input, (code, size))) => {
                    let (rest, content) = take(size)(input)?;

                    match code {
                        _ => {}
                    }

                    remaining = rest
                }
                Err(e) => return Err(e),
            }
        }

        Ok((input, module))
    }
}

fn decode_section_header(input: &[u8]) -> IResult<&[u8], (SectionCode, u32)> {
    let (input, (code, size)) = pair(le_u8, leb128_u32)(input)?;

    Ok((
        input,
        (
            SectionCode::from_u8(code).expect("unexpected section code"),
            size,
        ),
    ))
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

    #[test]
    fn decode_simplest_func() -> Result<()> {
        let wasm = wat::parse_str("(module (func))")?;
        let module = Module::new(&wasm)?;

        assert_eq!(module, Module::default());

        Ok(())
    }
}
