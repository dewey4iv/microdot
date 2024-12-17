use crate::error::Error;

use crate::serialize::Serialize;

use super::header::Header;

#[derive(Debug)]
pub struct SerializeStructHelper<'a> {
    offset: usize,
    id_serial: u8,
    buf: &'a mut [u8],
}

impl<'a> SerializeStructHelper<'a> {
    pub fn new(buf: &'a mut [u8]) -> Self {
        Self {
            buf,
            offset: 0,
            id_serial: 1,
        }
    }

    pub fn serialize_fields(&mut self, fields: &[&dyn Serialize]) -> Result<usize, Error> {
        for field in fields.iter() {
            let buf = &mut self.buf[self.offset..];

            let (header_buf, payload_buf) = buf.split_at_mut(3);

            let mut bytes_written = field.serialize(payload_buf)?;

            let header = Header {
                id: self.id_serial,
                size: bytes_written,
            };

            bytes_written += header.serialize(header_buf)?;

            self.id_serial += 1;
            self.offset += bytes_written;
        }

        Ok(self.offset)
    }

    pub fn serialize_field(&mut self, field: &dyn Serialize) -> Result<usize, Error> {
        let (header_buf, payload_buf) = self.buf.split_at_mut(self.offset + 3);

        let mut bytes_written = field.serialize(payload_buf)?;

        let header = Header {
            id: self.id_serial,
            size: bytes_written,
        };

        bytes_written += header.serialize(header_buf)?;

        self.id_serial += 1;
        self.offset += bytes_written;

        Ok(bytes_written)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    pub struct ExmapleStruct {
        id: u16,
        success: bool,
        name: &'static str,
    }

    impl Serialize for ExmapleStruct {
        fn serialize(&self, buf: &mut [u8]) -> Result<usize, Error> {
            let mut helper = SerializeStructHelper::new(buf);

            helper.serialize_fields(&[&self.id, &self.success, &self.name])
        }
    }

    #[test]
    fn serialize_struct_helper_should_serialize() {
        let example = ExmapleStruct {
            id: 1,
            success: true,
            name: "bob dylan",
        };

        let mut buf = [0u8; 32];

        match example.serialize(&mut buf) {
            Ok(bytes_written) => {
                assert_eq!(bytes_written, 21);
                // dbg!(&buf[..]);
                assert_eq!(&buf[..5], &[1, 0, 2, 0, 1]);
                assert_eq!(&buf[5..9], &[2, 0, 1, 0]);
                assert_eq!(
                    &buf[9..21],
                    &[3, 0, 9, 98, 111, 98, 32, 100, 121, 108, 97, 110]
                );
            }
            Err(err) => {
                dbg!(err);

                unreachable!();
            }
        }
    }
}
