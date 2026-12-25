//! A self-signed certificate and key for local play and for tests.
//!
//! The certificate is valid for `localhost`, the loopback addresses, the
//! address an Android emulator reaches its host by, and any name given. A
//! client trusts the certificate file itself and nothing else. It is not
//! for a deployment.

mod error;

use std::fs;
use std::path::{Path, PathBuf};

pub use error::DevCertError;

/// The names every certificate made here is valid for.
pub const LOCAL_NAMES: [&str; 4] = ["localhost", "127.0.0.1", "::1", "10.0.2.2"];

/// The file the certificate is written to.
pub const CERTIFICATE_FILE: &str = "cert.pem";

/// The file the private key is written to.
pub const PRIVATE_KEY_FILE: &str = "key.pem";

/// A certificate and its private key, both as PEM text.
#[derive(Clone)]
pub struct DevCert {
    pub certificate_pem: String,
    pub private_key_pem: String,
}

/// Where a certificate and its key were written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DevCertFiles {
    pub certificate: PathBuf,
    pub private_key: PathBuf,
}

/// Makes a self-signed certificate for [`LOCAL_NAMES`] and `extra_names`.
/// A name that reads as an IP address is certified as an address.
pub fn generate(extra_names: &[String]) -> Result<DevCert, DevCertError> {
    let names: Vec<String> = LOCAL_NAMES
        .iter()
        .map(|name| (*name).to_owned())
        .chain(extra_names.iter().cloned())
        .collect();
    let certified = rcgen::generate_simple_self_signed(names)?;
    Ok(DevCert {
        certificate_pem: certified.cert.pem(),
        private_key_pem: certified.signing_key.serialize_pem(),
    })
}

/// Makes a certificate and writes it into `folder` as `cert.pem` and
/// `key.pem`. The folder is made when it is not there. Only the owner can
/// read the key file.
pub fn write(folder: &Path, extra_names: &[String]) -> Result<DevCertFiles, DevCertError> {
    let made = generate(extra_names)?;
    fs::create_dir_all(folder).map_err(|cause| DevCertError::Write {
        path: folder.to_owned(),
        cause,
    })?;
    let files = DevCertFiles {
        certificate: folder.join(CERTIFICATE_FILE),
        private_key: folder.join(PRIVATE_KEY_FILE),
    };
    fs::write(&files.certificate, made.certificate_pem).map_err(|cause| DevCertError::Write {
        path: files.certificate.clone(),
        cause,
    })?;
    write_private(&files.private_key, made.private_key_pem.as_bytes()).map_err(|cause| {
        DevCertError::Write {
            path: files.private_key.clone(),
            cause,
        }
    })?;
    Ok(files)
}

#[cfg(unix)]
fn write_private(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};

    const OWNER_ONLY: u32 = 0o600;

    let mut file = fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(OWNER_ONLY)
        .open(path)?;
    file.set_permissions(fs::Permissions::from_mode(OWNER_ONLY))?;
    file.write_all(bytes)
}

#[cfg(not(unix))]
fn write_private(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    fs::write(path, bytes)
}
