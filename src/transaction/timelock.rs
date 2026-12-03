use crate::{define_enum, define_simple_type};

/// The most keys one `CleanExpiredProposals` call accepts; the runtime fails to decode more.
pub const MAX_PROPOSAL_KEYS_PER_CLEANUP: usize = 128;

define_simple_type!(
    /// A timelock proposal id, encoded as 0x-prefixed hex in JSON.
    /// Mirrors the runtime's `ProposalId = HexHash`.
    #[cfg_attr(feature = "schema", derive(sov_universal_wallet::UniversalWallet))]
    ProposalId(
        #[serde(with = "crate::transaction::serde_hex")]
        #[schemars(with = "String")]
        #[cfg_attr(feature = "schema", sov_wallet(display = "hex"))]
        [u8; 32]
    ) + Copy
        + Debug
);

impl std::fmt::Display for ProposalId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "0x{}", hex::encode(self.0))
    }
}

/// A pending proposal: its owner and id. Mirrors the runtime's tuple struct `ProposalKey<S>`.
#[derive(
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
    borsh::BorshDeserialize,
    borsh::BorshSerialize,
    serde::Deserialize,
    serde::Serialize,
    schemars::JsonSchema,
)]
#[cfg_attr(feature = "schema", derive(sov_universal_wallet::UniversalWallet))]
pub struct ProposalKey<Address>(pub Address, pub ProposalId);

/// The runtime's `Display`, which is also its pagination cursor format.
impl<Address: std::fmt::Display> std::fmt::Display for ProposalKey<Address> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}/proposals/{}", self.0, self.1)
    }
}

define_enum! {
    /// CallMessage for the Timelock module.
    #[non_exhaustive]
    #[strum_discriminants(non_exhaustive)]
    enum CallMessage<Address> {
        /// Permissionless, but any missing or unexpired key reverts the whole call.
        CleanExpiredProposals {
            /// At most [`MAX_PROPOSAL_KEYS_PER_CLEANUP`].
            proposal_keys: Vec<ProposalKey<Address>>,
        } = 2,
    }
}
