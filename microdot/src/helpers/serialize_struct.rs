use crate::error::Error;

use crate::serialize::Serialize;

use super::header::Header;
use super::HEADER_SIZE;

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
        let starting_offset = self.offset;

        for field in fields.iter() {
            let buf = &mut self.buf[self.offset..];

            let (header_buf, payload_buf) = buf.split_at_mut(HEADER_SIZE);

            let mut bytes_written = field.serialize(payload_buf)?;

            let header = Header {
                id: self.id_serial,
                size: bytes_written,
            };

            bytes_written += header.serialize(header_buf)?;

            #[cfg(test)]
            dbg!(bytes_written);
            #[cfg(test)]
            dbg!(self.offset);
            #[cfg(test)]
            dbg!(&buf[..bytes_written]);

            self.id_serial += 1;
            self.offset += bytes_written;
        }

        Ok(self.offset - starting_offset)
    }

    pub fn serialize_field(&mut self, field: &dyn Serialize) -> Result<usize, Error> {
        self.serialize_fields(&[field])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    pub struct ComplexStruct {
        id: u16,
        success: bool,
        name: &'static str,
    }

    impl Serialize for ComplexStruct {
        fn serialize(&self, buf: &mut [u8]) -> Result<usize, Error> {
            let mut helper = SerializeStructHelper::new(buf);

            helper.serialize_fields(&[&self.id, &self.success, &self.name])
        }
    }

    #[test]
    fn serialize_struct_helper_should_serialize() {
        let example = ComplexStruct {
            id: 1,
            success: true,
            name: "bob dylan",
        };

        let mut buf = [0u8; 64];

        match example.serialize(&mut buf) {
            Ok(bytes_written) => {
                dbg!(&buf[..bytes_written]);
                assert_eq!(bytes_written, 21);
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

    pub struct SimpleStruct {
        id: u16,
    }

    impl Serialize for SimpleStruct {
        fn serialize(&self, buf: &mut [u8]) -> Result<usize, Error> {
            let mut helper = SerializeStructHelper::new(buf);

            helper.serialize_field(&self.id)
        }
    }

    #[test]
    fn serialize_struct_helper_should_serialize_single_field_struct() {
        let example = SimpleStruct { id: 1 };

        let mut buf = [0u8; 32];

        match example.serialize(&mut buf) {
            Ok(bytes_written) => {
                assert_eq!(bytes_written, 5);

                assert_eq!(&buf[..bytes_written], &[1, 0, 2, 0, 1]);
            }
            Err(err) => {
                dbg!(err);

                unreachable!();
            }
        }
    }

    pub struct NestedStruct {
        id: u16,
        cmplx: ComplexStruct,
        simpl: SimpleStruct,
    }

    impl Serialize for NestedStruct {
        fn serialize(&self, buf: &mut [u8]) -> Result<usize, Error> {
            let mut helper = SerializeStructHelper::new(buf);

            helper.serialize_fields(&[&self.id, &self.cmplx, &self.simpl])
        }
    }

    #[test]
    fn serialize_struct_helper_should_serialize_nested_struct() {
        let mut buf = [0u8; 32];

        let example = NestedStruct {
            id: 16,
            cmplx: ComplexStruct {
                id: 33,
                success: true,
                name: "bob",
            },
            simpl: SimpleStruct { id: 22 },
        };

        match example.serialize(&mut buf) {
            Ok(bytes_written) => {
                dbg!(&buf[..bytes_written]);

                assert_eq!(bytes_written, 31);

                assert_eq!(&buf[..5], &[1, 0, 2, 0, 16]);
                assert_eq!(
                    &buf[5..23],
                    &[2, 0, 15, 1, 0, 2, 0, 33, 2, 0, 1, 0, 3, 0, 3, 98, 111, 98]
                );
                assert_eq!(&buf[23..bytes_written], &[3, 0, 5, 1, 0, 2, 0, 22]);
            }
            Err(err) => {
                dbg!(err);

                unreachable!();
            }
        }
    }
}
