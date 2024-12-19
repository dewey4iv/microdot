use crate::MicrodotError;

pub trait Size {
    const SIZE: u16;
}

pub trait Serialize {
    fn serialize(&self, buf: &mut [u8]) -> Result<usize, MicrodotError>;
}

impl Serialize for u16 {
    fn serialize(&self, buf: &mut [u8]) -> Result<usize, MicrodotError> {
        if buf.len() < 2 {
            return Err(MicrodotError::invalid_length());
        }

        for (i, byte) in self.to_be_bytes().iter().enumerate() {
            buf[i] = *byte;
        }

        Ok(2)
    }
}

impl Serialize for &str {
    fn serialize(&self, buf: &mut [u8]) -> Result<usize, MicrodotError> {
        let bytes = self.as_bytes();

        bytes.serialize(buf)
    }
}

impl Serialize for dyn AsRef<str> {
    fn serialize(&self, buf: &mut [u8]) -> Result<usize, MicrodotError> {
        self.as_ref().serialize(buf)
    }
}

impl Serialize for &[u8] {
    fn serialize(&self, buf: &mut [u8]) -> Result<usize, MicrodotError> {
        if buf.len() < self.len() {
            return Err(MicrodotError::invalid_length());
        }

        let mut bytes_written = 0;

        for byte in self.iter() {
            buf[bytes_written] = *byte;
            bytes_written += 1;
        }

        Ok(bytes_written)
    }
}

impl Serialize for bool {
    fn serialize(&self, buf: &mut [u8]) -> Result<usize, MicrodotError> {
        let byte = match self {
            true => 0,
            false => 1,
        };

        buf[0] = byte;

        Ok(1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_should_work() {
        pub struct Id<'a>(&'a [u8; 6]);

        impl Serialize for Id<'_> {
            fn serialize(&self, buf: &mut [u8]) -> Result<usize, MicrodotError> {
                if buf.len() < 6 {
                    return Err(MicrodotError::invalid_length());
                }

                for (i, byte) in self.0.iter().enumerate() {
                    buf[i] = *byte;
                }

                Ok(6)
            }
        }
    }
}
