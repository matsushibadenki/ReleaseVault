//! Mac authentication uses a device-bound enclave key. Passkey unlock uses the OS credential provider’s PRF.
use crate::{
    pqc::WrappedKey,
    vault::{self, Key, R},
};
use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

const PQC_RECORD: &[u8] = b"RVDEVICE/2\0";

#[derive(Serialize, Deserialize)]
struct HybridRecord {
    #[serde(with = "vault::blob")]
    platform: Vec<u8>,
    key: WrappedKey,
}

#[cfg(target_os = "macos")]
mod native {
    extern "C" {
        pub fn rv_passkey_available() -> i32;
        pub fn rv_passkey_enroll(key: *const u8, record: *mut u8, capacity: usize) -> usize;
        pub fn rv_passkey_open(record: *const u8, len: usize, key: *mut u8) -> i32;
        pub fn rv_device_available() -> i32;
        pub fn rv_device_enroll(key: *const u8, record: *mut u8, capacity: usize) -> usize;
        pub fn rv_device_open(record: *const u8, len: usize, key: *mut u8) -> i32;
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Method {
    Mac,
    Passkey,
}
impl Method {
    pub fn table(self) -> &'static str {
        match self {
            Self::Mac => "device_unlock",
            Self::Passkey => "passkey_unlock",
        }
    }
    pub fn error(self) -> &'static str {
        match self {
            Self::Mac => "device",
            Self::Passkey => "passkey",
        }
    }
    pub fn available(self) -> bool {
        #[cfg(target_os = "macos")]
        {
            unsafe {
                (match self {
                    Self::Mac => native::rv_device_available(),
                    Self::Passkey => native::rv_passkey_available(),
                }) == 1
            }
        }
        #[cfg(not(target_os = "macos"))]
        {
            false
        }
    }
    fn audience(self) -> &'static str {
        match self {
            Self::Mac => "dev.releasevault.mac",
            Self::Passkey => "dev.releasevault.passkey",
        }
    }

    pub fn enroll_pqc(self, key: &Key) -> R<Vec<u8>> {
        let gate = Zeroizing::new(vault::random());
        let wrapped = WrappedKey::new(&gate, key, self.audience())?;
        let platform = self.enroll(&gate)?;
        let mut record = PQC_RECORD.to_vec();
        serde_json::to_writer(
            &mut record,
            &HybridRecord {
                platform,
                key: wrapped,
            },
        )
        .map_err(|_| self.error())?;
        Ok(record)
    }

    pub fn open_record(self, record: &[u8]) -> R<Key> {
        let Some(data) = record.strip_prefix(PQC_RECORD) else {
            return self.open(record);
        };
        if data.len() > 32 * 1024 {
            return Err(self.error().into());
        }
        let parsed: HybridRecord = serde_json::from_slice(data).map_err(|_| self.error())?;
        let gate = self.open(&parsed.platform)?;
        parsed
            .key
            .open(&gate, self.audience())
            .map_err(|_| self.error().into())
    }

    fn enroll(self, key: &Key) -> R<Vec<u8>> {
        #[cfg(target_os = "macos")]
        {
            let mut record = vec![0u8; 8192];
            // FFI writes at most capacity bytes; key is exactly 32 bytes.
            let n = unsafe {
                (match self {
                    Self::Mac => native::rv_device_enroll,
                    Self::Passkey => native::rv_passkey_enroll,
                })(key.as_ptr(), record.as_mut_ptr(), record.len())
            };
            if n > 0 && n <= record.len() {
                record.truncate(n);
                return Ok(record);
            }
        }
        let _ = key;
        Err(self.error().into())
    }
    fn open(self, record: &[u8]) -> R<Key> {
        #[cfg(target_os = "macos")]
        if !record.is_empty() && record.len() <= 8192 {
            let mut key = zeroize::Zeroizing::new([0; 32]);
            if unsafe {
                (match self {
                    Self::Mac => native::rv_device_open,
                    Self::Passkey => native::rv_passkey_open,
                })(record.as_ptr(), record.len(), key.as_mut_ptr())
            } == 1
            {
                return Ok(key);
            }
        }
        let _ = record;
        Err(self.error().into())
    }
}
