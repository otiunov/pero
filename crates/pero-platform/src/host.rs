//! The host name.

use crate::sys;

/// The name of this machine, as the system reports it.
///
/// It is what `uname -n` prints, unchanged: it is not shortened and not looked up.
pub fn host_name() -> Result<String, HostNameError> {
    let bytes = sys::host_name().map_err(|source| HostNameError::Os { source })?;
    String::from_utf8(bytes).map_err(|error| HostNameError::NotUtf8 {
        name: String::from_utf8_lossy(error.as_bytes()).into_owned(),
    })
}

/// Why the host name could not be read.
#[derive(Debug, thiserror::Error)]
pub enum HostNameError {
    /// The system did not give the name.
    #[error("cannot read the host name")]
    Os {
        /// The answer of the system.
        #[source]
        source: std::io::Error,
    },
    /// The name is not UTF-8.
    #[error("the host name {name:?} is not valid UTF-8")]
    NotUtf8 {
        /// The name, with every invalid sequence replaced by U+FFFD.
        name: String,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_host_name_is_not_empty_and_holds_no_zero_byte() {
        let name = host_name().unwrap();
        assert!(!name.is_empty());
        assert!(!name.contains('\0'));
    }
}
