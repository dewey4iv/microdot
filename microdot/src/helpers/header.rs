use crate::deserialize::Deserialize;
use crate::error::Error;

use crate::serialize::Serialize;

pub const HEADER_SIZE: usize = 3;

#[derive(Debug, PartialEq, Eq)]
pub struct Header {
    pub id: u8,
    pub size: usize,
}

impl Serialize for Header {
    fn serialize(&self, buf: &mut [u8]) -> Result<usize, Error> {
        if buf.len() < HEADER_SIZE {
            return Err(Error::invalid_length());
        }

        let mut offset = 0;

        buf[offset] = self.id;
        offset += 1;

        for byte in (self.size as u16).to_be_bytes() {
            buf[offset] = byte;
            offset += 1;
        }

        Ok(offset)
    }
}

impl<'a> Deserialize<'a> for Header {
    fn deserialize(buf: &'a [u8]) -> Result<Self, Error> {
        if buf.len() != 3 {
            return Err(Error::invalid_length());
        }

        let id = buf[0];

        let buf = buf[1..].try_into()?;
        let size = u16::from_be_bytes(buf) as usize;

        Ok(Self { id, size })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn header_should_serialize() {
        let header = Header { id: 1, size: 5 };

        let mut buf = [0u8; 3];

        match header.serialize(&mut buf) {
            Ok(bytes_written) => {
                assert_eq!(bytes_written, 3);
                assert_eq!(&buf[..], &[1, 0, 5]);
            }
            Err(err) => {
                dbg!(err);

                unreachable!();
            }
        }
    }

    #[test]
    fn header_should_deserialize() {
        let buf = &[1, 0, 5];

        match Header::deserialize(buf) {
            Ok(header) => {
                assert_eq!(header, Header { id: 1, size: 5 });
            }
            Err(err) => {
                dbg!(err);

                unreachable!();
            }
        }
    }
}
