//! Keeper operations.

use crate::decimals::PositiveDecimal;
use crate::define_enum;
use crate::time::UnixTimestampMicros;
use crate::types::{AdminType, AssetId, FeeTier, MarketId};

mod args;
pub use args::*;

define_enum! {
    /// Keeper operations requiring specific admin privileges.
    ///
    /// These operations are typically called by automated keepers/bots
    /// and require specific admin types (Pricing, Funding, Credits,
    /// FeeTier, Referrals, MarketStatus).
    #[non_exhaustive]
    #[strum_discriminants(non_exhaustive)]
    enum KeeperAction<Address> {
        // Pricing Admin Operations (0-9)
        /// Update oracle prices (PricingAdmin).
        UpdateOraclePrices {
            prices: Vec<OraclePriceUpdateArgs>,
            publish_timestamp: UnixTimestampMicros,
        } = 0,

        /// Update mark prices (PricingAdmin).
        UpdateMarkPrices {
            prices: Vec<MarkPriceUpdateArgs>,
            publish_timestamp: UnixTimestampMicros,
        } = 1,

        /// Deprecated - `UpdateMarkPrices` updates premium indexes.
        UpdatePremiumIndexes { market_ids: Vec<MarketId> } = 2,

        /// Update oracle prices using signed Pyth payloads (PricingAdmin).
        UpdateOraclePricesWithPythProofs {
            prices: Vec<OraclePriceUpdateWithPythProofArgs>,
            publish_timestamp: UnixTimestampMicros,
        } = 3,

        /// Update internal pricing for rwa perp markets (PricingAdmin).
        UpdateInternalPrices {
            market_ids: Vec<MarketId>,
        } = 4,
        // Reserved: 5-9

        // Funding Admin Operations (10-19)
        /// Update funding rates for markets (FundingAdmin).
        UpdateFunding { market_ids: Vec<MarketId> } = 10,
        // Reserved: 11-19

        // Credits Admin Operations (20-29)
        /// Deprecated - use `UpdateTradingCredits` instead.
        AddTradingCredits {
            user_address: Address,
            amount: PositiveDecimal,
        } = 20,

        /// Deprecated - use `UpdateTradingCredits` instead.
        RemoveTradingCredits {
            user_address: Address,
            amount: PositiveDecimal,
        } = 21,

        /// Add or remove trading credits for a list of users (add: anyone, remove: CreditsAdmin)
        UpdateTradingCredits {
            args: Vec<TradingCreditsArgs<Address>>,
        } = 22,
        // Reserved: 23-29

        // FeeTier Admin Operations (30-39)
        /// Update user's fee tier (FeeTierAdmin).
        UpdateUserFeeTier { address: Address, fee_tier: FeeTier } = 30,

        /// Update a given user's fee discount (in bps) (FeeTierAdmin).
        UpdateUserFeeDiscountBps {
            address: Address,
            fee_discount_bps: u16,
        } = 31,

        /// Update a given list of users' margin discount (FeeTierAdmin).
        UpdateUserMarginDiscount {
            args: Vec<UpdateUserMarginDiscountArgs<Address>>,
        } = 32,
        // Reserved: 33-39

        // Referrals Admin Operations (40-49)
        /// Set a user's cumulative referral rewards to an absolute amount (ReferralsAdmin).
        SetCumulativeReferralRewards {
            address: Address,
            asset_id: AssetId,
            amount: PositiveDecimal,
        } = 40,
        // Reserved: 41-49

        // MarketStatusAdmin Operations (50-59)
        /// Allows for transitions between:
        ///  Halted -> Active / PostOnly / CancelOnly / ReduceOnly
        ///  Active => PostOnly / CancelOnly / ReduceOnly / Halted
        ///  PostOnly => Active / CancelOnly / ReduceOnly / Halted
        ///  CancelOnly => Active / PostOnly / ReduceOnly / Halted
        ///  ReduceOnly => Active / PostOnly / CancelOnly / Halted
        ///
        /// ReduceOnly is for perp markets only. Halting a perp market settles it at its mark
        /// price, which must be fresh.
        SetMarketsTradingStatus {
            args: Vec<SetMarketTradingStatusArgs>,
        } = 50,

        /// Halt a borrow/lend pool (MarketStatusAdmin).
        HaltBorrowLendPool {
            asset_id: AssetId,
        } = 51,

        /// Unhalt a borrow/lend pool (MarketStatusAdmin).
        UnhaltBorrowLendPool {
            asset_id: AssetId,
        } = 52,

        /// Halt a perp market with settlement price (MarketStatusAdmin).
        HaltPerpMarket {
            market_id: MarketId,
            settlement_price: PositiveDecimal,
        } = 53,
    }
}
impl<Address> KeeperAction<Address> {
    /// Returns the specific admin type required for this keeper operation.
    #[must_use]
    pub fn required_admin_type(&self) -> AdminType {
        #[allow(clippy::match_same_arms)]
        match self {
            Self::UpdateOraclePrices { .. }
            | Self::UpdateMarkPrices { .. }
            | Self::UpdatePremiumIndexes { .. }
            | Self::UpdateOraclePricesWithPythProofs { .. }
            | Self::UpdateInternalPrices { .. } => AdminType::Pricing,
            Self::SetMarketsTradingStatus { .. }
            | Self::HaltBorrowLendPool { .. }
            | Self::UnhaltBorrowLendPool { .. }
            | Self::HaltPerpMarket { .. } => AdminType::MarketStatus,
            Self::UpdateFunding { .. } => AdminType::Funding,
            Self::AddTradingCredits { .. }
            | Self::RemoveTradingCredits { .. }
            | Self::UpdateTradingCredits { .. } => AdminType::Credits,
            Self::UpdateUserFeeTier { .. }
            | Self::UpdateUserFeeDiscountBps { .. }
            | Self::UpdateUserMarginDiscount { .. } => AdminType::FeeTier,
            Self::SetCumulativeReferralRewards { .. } => AdminType::Referrals,
        }
    }

    /// Whether this action is deprecated and always rejected.
    #[must_use]
    pub fn is_deprecated(&self) -> bool {
        matches!(
            self,
            Self::UpdatePremiumIndexes { .. }
                | Self::AddTradingCredits { .. }
                | Self::RemoveTradingCredits { .. }
        )
    }
}
