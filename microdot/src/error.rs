use core::array::TryFromSliceError;
use core::str::Utf8Error;

#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Debug, PartialEq)]
pub struct Error {
    pub kind: ErrorKind,
}

impl Error {
    pub fn invalid_length() -> Self {
        Self {
            kind: ErrorKind::InvalidLength,
        }
    }

    pub fn missing_field(field: &'static str) -> Self {
        Self {
            kind: ErrorKind::MissingField(field),
        }
    }

    pub fn unknown_id(id: u8) -> Self {
        Self {
            kind: ErrorKind::UnknownId(id),
        }
    }

    pub fn invalid_payload() -> Self {
        Self {
            kind: ErrorKind::InvalidPayload,
        }
    }
}

#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Debug, PartialEq)]
pub enum ErrorKind {
    InvalidLength,
    TryFromSliceError,
    Utf8Error,
    MissingField(&'static str),
    UnknownId(u8),
    InvalidPayload,
}

impl From<Utf8Error> for Error {
    fn from(_err: Utf8Error) -> Self {
        Self {
            kind: ErrorKind::Utf8Error,
        }
    }
}

impl From<TryFromSliceError> for Error {
    fn from(_err: TryFromSliceError) -> Self {
        Self {
            kind: ErrorKind::TryFromSliceError,
        }
    }
}
