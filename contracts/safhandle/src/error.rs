use cosmwasm_std::StdError;
use thiserror::Error;

/// Error variants match the names documented in `docs/CONTRACT_API.md`.
#[derive(Error, Debug, PartialEq)]
pub enum ContractError {
    #[error("{0}")]
    Std(#[from] StdError),

    #[error("Unauthorized")]
    Unauthorized,

    #[error("Invalid name")]
    InvalidName,

    #[error("Email addresses are not valid names")]
    EmailNotAllowed,

    #[error("Reserved name")]
    ReservedName,

    #[error("Name already taken")]
    NameTaken,

    #[cfg(feature = "phone")]
    #[error("Invalid phone number")]
    InvalidPhone,

    #[cfg(feature = "phone")]
    #[error("Phone already taken")]
    PhoneTaken,

    #[error("Incorrect fee amount")]
    InsufficientFee,

    #[error("Record not found")]
    NotFound,

    #[error("Address already owns a name")]
    AlreadyOwnsName,

    #[cfg(feature = "phone")]
    #[error("Address already owns a phone")]
    AlreadyOwnsPhone,
}
