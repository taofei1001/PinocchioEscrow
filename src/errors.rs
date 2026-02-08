use pinocchio::error::ProgramError;
use core::fmt;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum EscrowError {
    NotRentExempt = 0,
    NotSigner = 1,
    InvalidOwner = 2,
    InvalidAccountData = 3,
    InvalidAddress = 4,
}

impl From<EscrowError> for ProgramError {
    fn from(error: EscrowError) -> Self {
        ProgramError::Custom(error as u32)
    }
}

impl fmt::Display for EscrowError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EscrowError::NotRentExempt => write!(f, "Lamport balance below rent-exempt threshold"),
            EscrowError::NotSigner => write!(f, "Not a signer"),
            EscrowError::InvalidOwner => write!(f, "Invalid owner"),
            EscrowError::InvalidAccountData => write!(f, "Invalid account data"),
            EscrowError::InvalidAddress => write!(f, "Invalid address"),
        }
    }
}
