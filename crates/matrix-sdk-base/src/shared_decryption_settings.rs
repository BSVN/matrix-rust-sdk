//! Decryption settings which can be changed while the client is running.

use std::sync::{Arc, PoisonError, RwLock};

use matrix_sdk_crypto::DecryptionSettings;

/// The decryption settings of a client, shared by all its clones, so that a
/// change is seen by every part of the client.
#[derive(Clone, Debug)]
pub struct SharedDecryptionSettings(Arc<RwLock<DecryptionSettings>>);

impl SharedDecryptionSettings {
    /// Create a shared value holding the given settings.
    pub fn new(settings: DecryptionSettings) -> Self {
        Self(Arc::new(RwLock::new(settings)))
    }

    /// The current settings.
    pub fn get(&self) -> DecryptionSettings {
        // The value is replaced as a whole, so a poisoned lock is still
        // consistent.
        self.0.read().unwrap_or_else(PoisonError::into_inner).clone()
    }

    /// Replace the settings, for this value and all its clones.
    pub fn set(&self, settings: DecryptionSettings) {
        *self.0.write().unwrap_or_else(PoisonError::into_inner) = settings;
    }
}

#[cfg(test)]
mod tests {
    use matrix_sdk_crypto::{DecryptionSettings, TrustRequirement};

    use super::SharedDecryptionSettings;

    fn settings(sender_device_trust_requirement: TrustRequirement) -> DecryptionSettings {
        DecryptionSettings { sender_device_trust_requirement }
    }

    #[test]
    fn a_change_is_seen_by_clones_in_both_directions() {
        let original = SharedDecryptionSettings::new(settings(TrustRequirement::Untrusted));
        let clone = original.clone();

        original.set(settings(TrustRequirement::CrossSignedOrLegacy));
        assert!(matches!(
            clone.get().sender_device_trust_requirement,
            TrustRequirement::CrossSignedOrLegacy
        ));

        clone.set(settings(TrustRequirement::Untrusted));
        assert!(matches!(
            original.get().sender_device_trust_requirement,
            TrustRequirement::Untrusted
        ));
    }
}
