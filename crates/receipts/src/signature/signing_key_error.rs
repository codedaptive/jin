use std::fmt;
use std::path::PathBuf;

/// Why a signing key could not be loaded, made or kept where it was asked to be. Each text but `EmptyPassword`'s
/// names the path, so the person running `tn` knows which file to look at.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SigningKeyError {
    /// No file at the key path.
    Missing { path: PathBuf },
    /// The password does not decrypt the key: minisign's checksum of the decrypted key did not match.
    WrongPassword { path: PathBuf },
    /// The key file could not be read, is not a minisign secret key, or its path cannot be made absolute: the path
    /// and why.
    Unreadable { path: PathBuf, why: String },
    /// A signing key is already at the path; making a new pair would replace it.
    AlreadyExists { path: PathBuf },
    /// The key path is inside a git or jj working copy, where it could be committed: the path and the working copy.
    InsideWorkingCopy { path: PathBuf, working_copy: PathBuf },
    /// A new key was asked for with an empty password, which would leave it unencrypted.
    EmptyPassword,
    /// A key file or its folder could not be written: the path and why.
    Write { path: PathBuf, why: String },
}

impl fmt::Display for SigningKeyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SigningKeyError::Missing { path } => write!(f, "no signing key at {}", path.display()),
            SigningKeyError::WrongPassword { path } => {
                write!(f, "wrong password for the signing key {}", path.display())
            }
            SigningKeyError::Unreadable { path, why } => {
                write!(f, "cannot read the signing key {}: {why}", path.display())
            }
            SigningKeyError::AlreadyExists { path } => {
                write!(f, "a signing key already exists at {}", path.display())
            }
            SigningKeyError::InsideWorkingCopy { path, working_copy } => write!(
                f,
                "the key path {} is inside the working copy at {}: keep the signing key outside every repository",
                path.display(),
                working_copy.display()
            ),
            SigningKeyError::EmptyPassword => {
                write!(f, "the signing key needs a password: an empty one would leave it unencrypted")
            }
            SigningKeyError::Write { path, why } => write!(f, "cannot write {}: {why}", path.display()),
        }
    }
}

impl std::error::Error for SigningKeyError {}
