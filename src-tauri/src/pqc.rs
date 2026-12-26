//! Local vault key protection using PQC Kit Profile 1.
use crate::vault::{self, Key, R};
use pqc_kit::{
    device_auth::{DeviceVerifier, LoginSession},
    signer_key_id, Recipient, Signer, VerifierKeyring,
};
use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

const ACCOUNT: &str = "ReleaseVault";
pub const PASSWORD: &str = "dev.releasevault.password";
const RECIPIENT_SEED_LEN: usize = 32;
const SIGNER_SEED_LEN: usize = 64;

#[derive(Serialize, Deserialize)]
pub struct WrappedKey {
    #[serde(with = "vault::blob")]
    protected_seeds: Vec<u8>,
    #[serde(with = "vault::blob")]
    signing_public_key: Vec<u8>,
    #[serde(with = "vault::blob")]
    envelope: Vec<u8>,
}

impl WrappedKey {
    pub fn new(gate: &Key, data_key: &Key, audience: &str) -> R<Self> {
        let recipient = Recipient::generate().map_err(|_| "crypto")?;
        let signer = Signer::generate().map_err(|_| "crypto")?;
        let mut material = Zeroizing::new(Vec::with_capacity(
            RECIPIENT_SEED_LEN + SIGNER_SEED_LEN + audience.len(),
        ));
        material.extend_from_slice(recipient.export_seed().as_slice());
        material.extend_from_slice(signer.export_seed().as_slice());
        material.extend_from_slice(audience.as_bytes());
        Ok(Self {
            protected_seeds: vault::seal(gate, &material)?,
            signing_public_key: signer.public_key(),
            envelope: pqc_kit::seal(&recipient.public_key(), data_key.as_slice())
                .map_err(|_| "crypto")?,
        })
    }

    pub fn open(&self, gate: &Key, audience: &str) -> R<Key> {
        let seeds_len = RECIPIENT_SEED_LEN + SIGNER_SEED_LEN;
        if self.protected_seeds.len() != seeds_len + audience.len() + 40
            || self.envelope.len() > 2048
            || self.signing_public_key.len() > 4096
        {
            return Err("damaged".into());
        }
        let material = vault::unseal(gate, &self.protected_seeds)?;
        if material.get(seeds_len..) != Some(audience.as_bytes()) {
            return Err("auth".into());
        }
        let recipient =
            Recipient::from_seed(&material[..RECIPIENT_SEED_LEN]).map_err(|_| "auth")?;
        let signer =
            Signer::from_seed(&material[RECIPIENT_SEED_LEN..seeds_len]).map_err(|_| "auth")?;
        self.confirm_signer(&signer, audience)?;
        let opened = Zeroizing::new(recipient.open(&self.envelope).map_err(|_| "auth")?);
        Ok(Zeroizing::new(
            opened.as_slice().try_into().map_err(|_| "damaged")?,
        ))
    }

    fn confirm_signer(&self, signer: &Signer, audience: &str) -> R<()> {
        let keys = VerifierKeyring::new([&self.signing_public_key]).map_err(|_| "auth")?;
        let id = signer_key_id(&self.signing_public_key).map_err(|_| "auth")?;
        let verifier = DeviceVerifier::new(ACCOUNT, audience, keys).map_err(|_| "auth")?;
        let login = LoginSession::generate().map_err(|_| "crypto")?;
        let challenge = verifier.issue_for_session(id, &login).map_err(|_| "auth")?;
        let response = challenge
            .respond(signer, ACCOUNT, audience)
            .map_err(|_| "auth")?;
        verifier
            .verify_for_session(&response, &login)
            .map_err(|_| "auth")?;
        login.end();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hybrid_wrap_rejects_wrong_gate_wrong_audience_and_tampering() {
        let gate = Zeroizing::new(vault::random());
        let data_key = Zeroizing::new(vault::random());
        let wrap = WrappedKey::new(&gate, &data_key, PASSWORD).unwrap();
        assert_eq!(*wrap.open(&gate, PASSWORD).unwrap(), *data_key);
        assert!(wrap
            .open(&Zeroizing::new(vault::random()), PASSWORD)
            .is_err());
        // Equal lengths exercise context matching, rather than rejection on length alone.
        assert!(wrap.open(&gate, "xev.releasevault.password").is_err());

        let mut wrong_signer = WrappedKey::new(&gate, &data_key, PASSWORD).unwrap();
        wrong_signer.signing_public_key = wrap.signing_public_key.clone();
        assert!(wrong_signer.open(&gate, PASSWORD).is_err());

        let mut tampered = wrap;
        let last = tampered.envelope.last_mut().unwrap();
        *last ^= 1;
        assert!(tampered.open(&gate, PASSWORD).is_err());
    }
}
