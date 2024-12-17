use core::str::from_utf8;

use crate::MicrodotError;

pub trait Deserialize<'a>: Sized {
    fn deserialize(buf: &'a [u8]) -> Result<Self, MicrodotError>;
}

impl<'a> Deserialize<'a> for u16 {
    fn deserialize(buf: &'a [u8]) -> Result<Self, MicrodotError> {
        let buf = buf[..2].try_into()?;
        let integer = u16::from_be_bytes(buf);

        Ok(integer)
    }
}

impl<'a> Deserialize<'a> for &'a str {
    fn deserialize(buf: &'a [u8]) -> Result<Self, MicrodotError> {
        let payload = from_utf8(buf)?;

        Ok(payload)
    }
}

impl<'a> Deserialize<'a> for bool {
    fn deserialize(buf: &'a [u8]) -> Result<Self, MicrodotError> {
        if buf.is_empty() {
            return Err(MicrodotError::invalid_length());
        }

        let byte = buf[0];

        match byte {
            0u8 => Ok(true),
            1u8 => Ok(false),
            _ => Err(MicrodotError::invalid_payload()),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::helpers::header::{Header, HEADER_SIZE};

    use super::*;

    pub struct Simple<'a> {
        name: &'a str,
        age: u16,
    }

    impl<'a> Deserialize<'a> for Simple<'a> {
        fn deserialize(buf: &'a [u8]) -> Result<Self, MicrodotError> {
            let mut offset = 0;

            let mut name = None;
            let mut age = None;

            while offset < buf.len() {
                let header = Header::deserialize(&buf[offset..offset + 3])?;
                let buf = &buf[offset + HEADER_SIZE..offset + HEADER_SIZE + header.size];

                match header.id {
                    0 => {
                        name = Some(<&str>::deserialize(buf)?);
                    }
                    1 => {
                        age = Some(u16::deserialize(buf)?);
                    }
                    _ => return Err(MicrodotError::unknown_id(header.id)),
                }

                offset += HEADER_SIZE + header.size;
            }

            let Some(name) = name else {
                return Err(MicrodotError::missing_field("name"));
            };

            let Some(age) = age else {
                return Err(MicrodotError::missing_field("age"));
            };

            Ok(Self { name, age })
        }
    }

    #[test]
    fn it_should_deserialize() {
        let buf = &[0, 0, 4, 110, 97, 109, 101, 1, 0, 2, 0, 37];

        match Simple::deserialize(buf) {
            Ok(simple) => {
                assert_eq!(simple.name, "name");
                assert_eq!(simple.age, 37);
            }
            Err(err) => {
                dbg!(err);

                unreachable!()
            }
        }
    }
}
