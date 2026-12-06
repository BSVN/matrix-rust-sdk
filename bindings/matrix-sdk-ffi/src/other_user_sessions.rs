// Copyright 2025 The Matrix.org Foundation C.I.C.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for that specific language governing permissions and
// limitations under the License.

use crate::device_info::DeviceVerificationState;

/// Verification state of a user's cross-signing identity, seen from this device.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum UserIdentityVerificationState {
    Verified,
    NotVerified,
    /// No cross-signing identity is known for this user.
    Unknown,
}

/// A session (device) of another user, with its verification state.
#[derive(uniffi::Record)]
pub struct OtherUserDevice {
    pub device_id: String,
    pub display_name: Option<String>,
    pub verification_state: DeviceVerificationState,
}

/// The identity state and the sessions of another user.
#[derive(uniffi::Record)]
pub struct OtherUserSessions {
    pub identity_state: UserIdentityVerificationState,
    pub devices: Vec<OtherUserDevice>,
}

pub(crate) fn identity_state_from(is_verified: Option<bool>) -> UserIdentityVerificationState {
    match is_verified {
        Some(true) => UserIdentityVerificationState::Verified,
        Some(false) => UserIdentityVerificationState::NotVerified,
        None => UserIdentityVerificationState::Unknown,
    }
}

pub(crate) fn device_state_from(is_verified: bool) -> DeviceVerificationState {
    if is_verified {
        DeviceVerificationState::Verified
    } else {
        DeviceVerificationState::NotVerified
    }
}

/// Moves unverified sessions to the top. The sort is stable, so the
/// relative order inside each group is kept.
pub(crate) fn sort_unverified_first(devices: &mut [OtherUserDevice]) {
    devices.sort_by_key(|d| matches!(d.verification_state, DeviceVerificationState::Verified));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn device(id: &str, state: DeviceVerificationState) -> OtherUserDevice {
        OtherUserDevice {
            device_id: id.to_owned(),
            display_name: None,
            verification_state: state,
        }
    }

    #[test]
    fn identity_state_maps_all_cases() {
        assert_eq!(identity_state_from(Some(true)), UserIdentityVerificationState::Verified);
        assert_eq!(identity_state_from(Some(false)), UserIdentityVerificationState::NotVerified);
        assert_eq!(identity_state_from(None), UserIdentityVerificationState::Unknown);
    }

    #[test]
    fn device_state_maps_both_cases() {
        assert!(matches!(device_state_from(true), DeviceVerificationState::Verified));
        assert!(matches!(device_state_from(false), DeviceVerificationState::NotVerified));
    }

    #[test]
    fn unverified_devices_come_first_and_order_is_stable() {
        let mut devices = vec![
            device("A", DeviceVerificationState::Verified),
            device("B", DeviceVerificationState::NotVerified),
            device("C", DeviceVerificationState::Verified),
            device("D", DeviceVerificationState::NotVerified),
        ];
        sort_unverified_first(&mut devices);
        let ids: Vec<&str> = devices.iter().map(|d| d.device_id.as_str()).collect();
        assert_eq!(ids, ["B", "D", "A", "C"]);
    }
}
