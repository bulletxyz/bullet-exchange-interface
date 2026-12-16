//! Protocol admin operations.

use crate::decimals::PositiveDecimal;
use crate::define_enum;
use crate::message::CreateVaultArgs;
use crate::types::{AdminType, AssetId, DegenMarketStatus, MarketId, OrderId, TriggerOrderId};

mod args;
pub use args::*;

define_enum! {
    /// Protocol admin operations.
    ///
    /// These operations require Protocol admin authorization and are used for
    /// protocol-level configuration, market management, and emergency actions.
    #[non_exhaustive]
    #[strum_discriminants(non_exhaustive)]
    enum AdminAction<Address> {
        // Market Operations (0-19)
        /// Initialize a new perp market.
        InitPerpMarket { args: InitPerpMarketArgs } = 0,

        /// Deprecated - use `UpdatePerpMarketV1` instead.
        UpdatePerpMarket { args: UpdatePerpMarketArgs } = 1,

        /// Initialize a new spot market.
        InitSpotMarket { args: InitSpotMarketArgs } = 2,

        /// Deprecated - use `UpdateSpotMarketV1` instead.
        UpdateSpotMarket { args: UpdateSpotMarketArgs } = 3,

        /// Deprecated - use `KeeperAction::HaltPerpMarket` instead.
        HaltPerpMarket {
            market_id: MarketId,
            settlement_price: PositiveDecimal,
        } = 4,

        /// Deprecated - use `KeeperAction::SetMarketsTradingStatus` instead.
        UnhaltPerpMarket { market_id: MarketId } = 5,

        /// Deprecated - use `KeeperAction::SetMarketsTradingStatus` instead.
        HaltSpotMarket { market_id: MarketId } = 6,

        /// Deprecated - use `KeeperAction::SetMarketsTradingStatus` instead.
        UnhaltSpotMarket { market_id: MarketId } = 7,

        /// Prune market data.
        PruneMarket { market_id: MarketId } = 8,

        /// Delete a market.
        DeleteMarket { market_id: MarketId } = 9,

        /// Cleanup user market state.
        CleanupUserMarketState {
            market_id: MarketId,
            users: Vec<Address>,
        } = 10,

        /// Deprecated - use `UpdatePerpMarketV1` instead.
        UpdatePerpLeverageTable {
            market_id: MarketId,
            args: SurrogateLeverageTableArgs,
        } = 11,

        /// Delete an asset.
        DeleteAsset { asset_id: AssetId } = 12,

        /// Deprecated - use `UpdateRwaPriceConfigV1` instead.
        UpdateRwaPriceConfig {
            market_id: MarketId,
            args: UpdateRwaPriceConfigArgs,
        } = 13,

        /// Update perp market configuration for one or more markets with the same values.
        UpdatePerpMarketV1 { args: UpdatePerpMarketArgsV1 } = 14,

        /// Update spot market configuration for one or more markets with the same values.
        UpdateSpotMarketV1 { args: UpdateSpotMarketArgsV1 } = 15,

        /// Update rwa pricing configuration for one or more markets with the same values.
        UpdateRwaPriceConfigV1 {
            market_ids: Vec<MarketId>,
            args: UpdateRwaPriceConfigArgs,
        } = 16,

        // Reserved: 17-19

        // Asset Operations (20-29)
        /// Deprecated - use `InitAssetInfoV1` instead.
        InitAssetInfo { args: InitAssetInfoArgs } = 20,

        /// Deprecated - use `UpdateAssetInfoV3` instead.
        UpdateAssetInfo { args: UpdateAssetInfoArgs } = 21,

        /// Initialize asset info with Pyth Lazer feed configuration.
        InitAssetInfoV1 { args: InitAssetInfoArgsV1 } = 22,

        /// Deprecated - use `UpdateAssetInfoV3` instead.
        UpdateAssetInfoV1 { args: UpdateAssetInfoArgsV1 } = 23,

        /// Deprecated - use `UpdateAssetInfoV3` instead.
        UpdateAssetInfoV2 { args: UpdateAssetInfoArgsV2 } = 24,

        /// Update asset info for one or more assets with the same values.
        UpdateAssetInfoV3 { args: UpdateAssetInfoArgsV3 } = 25,

        // Reserved: 26-29

        // Borrow/Lend Operations (30-39)
        /// Initialize a borrow/lend pool.
        InitBorrowLendPool { args: InitBorrowLendPoolArgs } = 30,

        /// Update borrow/lend pool configuration.
        UpdateBorrowLendPool { args: UpdateBorrowLendPoolArgs } = 31,

        /// Deprecated - use `KeeperAction::HaltBorrowLendPool` instead.
        HaltBorrowLendPool { asset_id: AssetId } = 32,

        /// Deprecated - use `KeeperAction::UnhaltBorrowLendPool` instead.
        UnhaltBorrowLendPool { asset_id: AssetId } = 33,
        // Reserved: 34-39

        // Configuration Operations (40-49)
        /// Deprecated - use `UpdateGlobalConfigV2` instead.
        UpdateGlobalConfig {
            args: UpdateGlobalConfigArgs<Address>,
        } = 40,

        /// Update perp liquidation configuration.
        UpdatePerpLiquidationConfig {
            args: UpdatePerpLiquidationConfigArgs,
        } = 41,

        /// Update global vault configuration.
        UpdateGlobalVaultConfig { args: UpdateGlobalVaultConfigArgs } = 42,

        /// Update admin addresses.
        UpdateAdmin {
            admin_type: AdminType,
            new_admin: Address,
        } = 43,

        /// Update global configuration with Pyth Lazer trusted signers.
        UpdateGlobalConfigV1 {
            args: UpdateGlobalConfigArgsV1<Address>,
        } = 44,

        /// Set global configuration fields; see [`GlobalConfigUpdate`].
        UpdateGlobalConfigV2 {
            updates: Vec<GlobalConfigUpdate<Address>>,
        } = 45,

        // Reserved: 46-49

        // Treasury Operations (50-59)
        /// Withdraw from protocol treasury.
        WithdrawFromTreasury {
            asset_id: AssetId,
            amount: PositiveDecimal,
            to: Address,
        } = 50,
        // Reserved: 51-59

        // Force/Emergency Operations (60-69)
        /// Force cancel user orders.
        CancelOrders {
            cancels: Vec<(MarketId, OrderId, Address)>,
        } = 60,

        /// Force cancel user trigger orders.
        CancelTriggerOrders {
            cancels: Vec<(MarketId, TriggerOrderId, Address)>,
        } = 61,

        /// Force settle perp positions.
        ForceSettlePerpPosition {
            market_id: MarketId,
            users: Vec<Address>,
        } = 62,

        /// Closes `counterparty_a`'s position against the SDL entity at `settlement_price`.
        /// Only reduces both sides; `size` caps the fill.
        AutoDeleverage {
            counterparty_a: Address,
            counterparty_a_sub_account_index: Option<u8>,
            /// Ignored: the SDL entity is always the counterparty.
            counterparty_b: Address,
            /// Ignored.
            counterparty_b_sub_account_index: Option<u8>,
            market_id: MarketId,
            size: Option<PositiveDecimal>,
            settlement_price: PositiveDecimal,
        } = 63,

        /// Admin deposit to any user account (creates account if needed).
        /// Funds come from the admin's wallet.
        Deposit {
            user_address: Address,
            asset_id: AssetId,
            amount: PositiveDecimal,
        } = 64,

        ForceRemoveDelegate { delegator: Address, delegate: Address } = 65,

        /// Initialize a new protocol-owned vault.
        ///
        /// Behaves identically to a user-created vault but is flagged with
        /// `AccountVariant::ProtocolVault` so future protocol-specific behavior
        /// (e.g. governance-only withdrawals, fee exemptions) can branch on it.
        InitProtocolVault { args: CreateVaultArgs<Address> } = 66,

        // Reserved: 67-69. 67 was SocialDeleverage (liquidation handlers now run it).

        // Degen Operations (70-79)
        /// Switch a market's degen book on or to close-only; see [`DegenMarketStatus`]. The
        /// market must have a degen book.
        SetDegenMarketStatus {
            market_id: MarketId,
            status: DegenMarketStatus,
        } = 70,

        /// Replace the deposit whitelist of a market's degen vault, whose leader holds no key.
        /// Empty lets anyone deposit. An address off the list can neither deposit nor cancel a
        /// queued withdrawal; withdrawing stays open to every holder.
        SetDegenVaultDepositors {
            market_id: MarketId,
            depositors: Vec<Address>,
        } = 71,

        /// Queue all shares each of `depositors` holds in a market's degen vault for withdrawal,
        /// ahead of the queue and past the lockup: the next run pays them at its NAV. An address
        /// holding no shares is skipped.
        RedeemDegenVaultDepositors {
            market_id: MarketId,
            depositors: Vec<Address>,
        } = 72,
    }
}

impl<Address> AdminAction<Address> {
    /// Whether this action is deprecated and always rejected.
    #[must_use]
    pub fn is_deprecated(&self) -> bool {
        matches!(
            self,
            Self::UpdateGlobalConfig { .. }
                | Self::UpdatePerpLeverageTable { .. }
                | Self::HaltBorrowLendPool { .. }
                | Self::HaltPerpMarket { .. }
                | Self::HaltSpotMarket { .. }
                | Self::InitAssetInfo { .. }
                | Self::UnhaltBorrowLendPool { .. }
                | Self::UnhaltPerpMarket { .. }
                | Self::UnhaltSpotMarket { .. }
                | Self::UpdateAssetInfo { .. }
                | Self::UpdateAssetInfoV1 { .. }
                | Self::UpdateAssetInfoV2 { .. }
                | Self::UpdatePerpMarket { .. }
                | Self::UpdateRwaPriceConfig { .. }
                | Self::UpdateSpotMarket { .. }
        )
    }
}
