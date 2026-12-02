//! User operations.

// Derived impls read the `#[deprecated]` variants' fields; allowing here doesn't affect
// downstream crates, which still get the warning.
#![allow(deprecated)]

use crate::decimals::PositiveDecimal;
use crate::define_enum;
use crate::string::CustomString;
use crate::time::UnixTimestampMicros;
use crate::types::{
    AssetId, MarketId, OrderIdKind, SpotCollateralTransferDirection, TradingMode, TriggerOrderId,
    TwapId,
};
mod args;
pub use args::*;

define_enum! {
    /// User operations requiring account ownership or delegation.
    ///
    /// These operations are authorized via `context.sender()` with optional delegate resolution.
    /// Operations include account management, trading, vault deposits, and user-initiated liquidations.
    #[non_exhaustive]
    #[strum_discriminants(non_exhaustive)]
    enum UserAction<Address> {
        // Account Operations (0-19)
        /// Deposit assets to perp margin account.
        #[deprecated(note = "use `UserAction::Transfer` instead")]
        Deposit {
            asset_id: AssetId,
            amount: PositiveDecimal,
        } = 0,

        /// Withdraw assets from perp margin account.
        #[deprecated(note = "use `UserAction::Transfer` instead")]
        Withdraw {
            asset_id: AssetId,
            amount: PositiveDecimal,
        } = 1,

        /// Deposit assets to spot collateral.
        #[deprecated(note = "use `UserAction::Transfer` instead")]
        DepositSpotCollateral {
            asset_id: AssetId,
            amount: PositiveDecimal,
        } = 2,

        /// Withdraw assets from spot collateral.
        #[deprecated(note = "use `UserAction::Transfer` instead")]
        WithdrawSpotCollateral {
            asset_id: AssetId,
            amount: PositiveDecimal,
        } = 3,

        /// Transfer assets between perp margin and spot collateral.
        #[deprecated(note = "use `UserAction::Transfer` instead")]
        TransferSpotCollateral {
            asset_id: AssetId,
            amount: PositiveDecimal,
            direction: SpotCollateralTransferDirection,
            sub_account_index: Option<u8>,
        } = 4,

        /// Borrow assets from spot pool.
        #[deprecated(note = "use `UserAction::Transfer` instead")]
        BorrowSpot {
            asset_id: AssetId,
            amount: PositiveDecimal,
            sub_account_index: Option<u8>,
        } = 5,

        /// Create a new sub-account.
        #[deprecated(note = "use `UserAction::Transfer` instead")]
        CreateSubAccount { index: u8 } = 6,

        /// Transfer assets between main account and sub-account.
        #[deprecated(note = "use `UserAction::Transfer` instead")]
        TransferToSubAccount {
            asset_id: AssetId,
            amount: PositiveDecimal,
            sub_account_index: u8,
            to_sub_account: bool,
        } = 7,

        /// Delegate trading permissions to another address.
        #[deprecated(note = "use `UserAction::DelegateUserV2` instead")]
        DelegateUser { delegate: Address, name: CustomString } = 8,

        /// Revoke delegation from an address.
        #[deprecated(note = "use `UserAction::RevokeDelegationV1` instead")]
        RevokeDelegation { delegate: Address } = 9,

        /// Update maximum leverage for a market.
        UpdateMaxLeverage {
            market_id: MarketId,
            max_leverage: u16,
            sub_account_index: Option<u8>,
        } = 10,

        /// Claim your own referral rewards.
        ClaimReferralRewards { asset_id: AssetId } = 11,

        /// Deposit USDC into an isolated market / isolated margin position.
        #[deprecated(note = "use `UserAction::Transfer` instead")]
        DepositIso {
            market_id: MarketId,
            amount: PositiveDecimal,
        } = 12,

        /// Withdraw USDC from an isolated market / isolated margin position.
        #[deprecated(note = "use `UserAction::Transfer` instead")]
        WithdrawIso {
            market_id: MarketId,
            amount: PositiveDecimal,
        } = 13,

        /// Set the trading mode of a perp ledger to cross or iso.
        ///
        /// A delegate may set it on the delegator's ledger.
        SetPerpLedgerTradingMode {
            market_id: MarketId,
            trading_mode: TradingMode,
            sub_account_index: Option<u8>,
        } = 14,

        /// Delegate trading permissions to another address allowing for sub accounts to be delegated.
        DelegateUserV1 {
            delegate: Address,
            name: CustomString,
            sub_account_index: Option<u8>,
        } = 15,

        /// Revoke delegation from an address allowing for sub accounts to revoke delegation.
        RevokeDelegationV1 {
            delegate: Address,
            sub_account_index: Option<u8>,
        } = 16,

        /// Delegate trading permissions with optional expiry and flags
        DelegateUserV2 {
            delegate: Address,
            name: CustomString,
            sub_account_index: Option<u8>,
            expires_at: Option<UnixTimestampMicros>,
            flags: u32,
        } = 17,

        /// Transfer an asset between two account/balance locations.
        ///
        /// Supersedes the deposit/withdraw/transfer variants above: `from` is
        /// always on the sender's account, while `to` combined with `to_address`
        /// identifies the destination (`to_address: None` = the sender's own
        /// account, `Some(addr)` = another account). `memo` carries a free-form
        /// end-to-end reference. USDC to the SDL entity's address (`to: Bank`) is
        /// a donation to its cash: no fee, minimum 1 USDC. From the master
        /// `Cross` to a vault's master `Cross` it is a fee-free vault deposit;
        /// delegates and admins may not deposit. It mints shares at the vault's
        /// NAV, within the vault's depositor whitelist, deposit assets, per-user
        /// cap, minimum deposit and deposit limit. A degen vault takes USDC only,
        /// with no whitelist or per-user cap, and queues the deposit to mint at
        /// a later run's NAV; queued deposits count against its deposit limit.
        /// From the fees admin's wallet to a vault's master `Cross` it is a
        /// grant: no shares are issued.
        Transfer {
            from: TransferEndpoint,
            to: TransferEndpoint,
            to_address: Option<Address>,
            asset_id: AssetId,
            amount: PositiveDecimal,
            memo: CustomString,
        } = 18,

        /// Set an account's self-trade group.
        ///
        /// Accounts sharing a `group` are treated as a single entity by the
        /// self-trade check, so they cannot trade against each other: a taker
        /// that meets a resting order of its own entity cancels it (`BootOrder`
        /// then `CancelOrder`) and keeps matching. A post-only order that would
        /// cross still fails, and a liquidation fills the victim's group and
        /// family rather than cancelling them. A master and its subs, and a
        /// vault and its leader, are bound to each other independently of
        /// `group` and cannot be separated by it.
        ///
        /// `address` names the account to configure:
        /// - `None` — the sender's own account, with `sub_account_index` applied
        ///   as elsewhere.
        /// - `Some(addr)` — that account, and `sub_account_index` is **ignored**.
        ///
        /// Joining a group — any `group` other than the account's own address —
        /// is an admin decision: only the MarketStatus or Protocol admin may do
        /// it, on any existing account.
        ///
        /// Leaving a group — `group` set to the account's own address — is
        /// allowed for the account itself, a sub-account whose recorded master
        /// is the sender, a vault the sender leads or its sub-account, and either admin. A delegate
        /// acts with its delegator's authority: on the delegator's own account
        /// and sub-accounts. A delegate of a vault may reset that vault; a
        /// delegate of the *leader* may not, since vault configuration is
        /// leader-only.
        ///
        /// A new account's group is an address, not its parent's current group:
        /// a master's own, a sub-account's master's, and a vault's or vault
        /// sub-account's leader's. Once reset to its own address, a sub-account
        /// or vault can return to that group only through an admin.
        SetAccountGroup {
            address: Option<Address>,
            group: Address,
            sub_account_index: Option<u8>,
        } = 19,

        // Order Operations (20-39)
        /// Place new orders on a market.
        PlaceOrders {
            market_id: MarketId,
            orders: Vec<NewOrderArgs>,
            replace: bool,
            sub_account_index: Option<u8>,
        } = 20,

        /// Amend existing orders (cancel + place).
        AmendOrders {
            market_id: MarketId,
            orders: Vec<AmendOrderArgs>,
            sub_account_index: Option<u8>,
        } = 21,

        /// Cancel specific orders.
        CancelOrders {
            market_id: MarketId,
            orders: Vec<CancelOrderArgs>,
            sub_account_index: Option<u8>,
        } = 22,

        /// Cancel all orders on a market.
        CancelMarketOrders {
            market_id: MarketId,
            sub_account_index: Option<u8>,
        } = 23,

        /// Create trigger orders for spot markets.
        CreateTriggerOrders {
            market_id: MarketId,
            trigger_orders: Vec<NewTriggerOrderArgs>,
            sub_account_index: Option<u8>,
        } = 24,

        /// Create take-profit/stop-loss for a perp position.
        CreatePositionTpsl {
            market_id: MarketId,
            tpsl_pair: TpslPair,
            size: Option<PositiveDecimal>,
            sub_account_index: Option<u8>,
        } = 25,

        /// Cancel trigger orders.
        CancelTriggerOrders {
            market_id: MarketId,
            trigger_order_ids: Vec<TriggerOrderId>,
            sub_account_index: Option<u8>,
        } = 26,

        /// Create TWAP orders
        CreateTwapOrder {
            market_id: MarketId,
            twap_order_args: NewTwapOrderArgs,
            sub_account_index: Option<u8>,
        } = 27,

        /// Cancel a TWAP order
        CancelTwapOrder {
            market_id: MarketId,
            twap_id: TwapId,
            sub_account_index: Option<u8>,
        } = 28,

        /// Cancel all orders for perp or spot
        CancelAllOrders { sub_account_index: Option<u8> } = 29,

        /// Place (expiring) orders after canceling a list of orders.
        CancelAndPlaceOrders {
            market_id: MarketId,
            cancels: Vec<OrderIdKind>,
            places: Vec<NewOrderArgs>,
            expiry_timestamp: Option<UnixTimestampMicros>,
            sub_account_index: Option<u8>,
        } = 30,

        /// High-risk "degen" trading: one position per user per market at up to
        /// 1000x, queued, filled and settled at the oracle price against the
        /// market's degen vault, never through the orderbook. Available only on
        /// markets whose degen vault holds deposits.
        ///
        /// See [`DegenAction`] for the open/close semantics.
        DegenTrade {
            market_id: MarketId,
            action: DegenAction,
            sub_account_index: Option<u8>,
        } = 31,

        // Reserved: 32-39


        // Pool Operations (40-49)
        /// Deposit USDC to the PnL pool.
        DepositToPnlPool { usdc_amount: PositiveDecimal } = 40,

        /// Settle user's PnL from the pool.
        SettleFromPnlPool { sub_account_index: Option<u8> } = 41,

        /// Deposit to the insurance fund. Rejected: the fund is deprecated; kept for decoding.
        #[deprecated(note = "the insurance fund is deprecated; SDL and ADL cover over-bankruptcy")]
        DepositToInsuranceFund { usdc_amount: PositiveDecimal } = 42,

        /// Deposit to protocol treasury.
        DepositToTreasury {
            asset_id: AssetId,
            amount: PositiveDecimal,
        } = 43,

        /// Claim accumulated borrow/lend protocol fees (permissionless).
        ClaimBorrowLendFees {} = 44,

        /// Deposit to the iso insurance fund. Rejected: the fund is deprecated; kept for decoding.
        #[deprecated(note = "the insurance fund is deprecated; SDL and ADL cover over-bankruptcy")]
        DepositToIsoInsuranceFund { market_id: MarketId, amount: PositiveDecimal } = 45,
        // Reserved: 46-49

        // Vault User Operations (50-59)
        /// Create a new vault (caller becomes the vault leader).
        CreateVault { args: CreateVaultArgs<Address> } = 50,

        /// Deposit assets to a vault. Delegates and admins may not deposit.
        #[deprecated(note = "use `UserAction::Transfer` into the vault's `Cross` bucket instead")]
        DepositToVault {
            vault_address: Address,
            asset_id: AssetId,
            amount: PositiveDecimal,
        } = 51,

        /// Queue a withdrawal from a vault.
        QueueWithdrawal {
            vault_address: Address,
            shares: PositiveDecimal,
        } = 52,

        /// Cancel the sender's oldest queued withdrawal from a vault.
        #[deprecated(note = "use `UserAction::CancelQueuedWithdrawalV1` instead")]
        CancelQueuedWithdrawal { vault_address: Address } = 53,

        /// Force withdraw from a vault (bypasses queue).
        ForceWithdrawVault {
            vault_address: Address,
            shares: PositiveDecimal,
        } = 54,

        /// Cancel the sender's queued withdrawals from a vault: the one queued at
        /// `withdrawal_timestamp`, or every one of them when it is `None`.
        CancelQueuedWithdrawalV1 {
            vault_address: Address,
            withdrawal_timestamp: Option<UnixTimestampMicros>,
        } = 55,

        // Reserved: 56-59

        // User-Initiated Liquidation Operations (60-69)
        /// Backstop liquidation for perp positions (user provides capital).
        #[deprecated(
            note = "use `UserAction::BackstopLiquidatePerpPositionsV1` with explicit priced positions; V0 `None` has no direct equivalent"
        )]
        BackstopLiquidatePerpPositions {
            address: Address,
            positions: Option<Vec<BackstopLiquidatePerpPositionArgs>>,
            sub_account_index: Option<u8>,
        } = 60,

        /// Liquidate borrow/lend liability (user provides capital).
        LiquidateBorrowLendLiability {
            liquidatee_address: Address,
            liability_asset_id: AssetId,
            collateral_asset_id: AssetId,
            liability_amount: PositiveDecimal,
            sub_account_index: Option<u8>,
        } = 61,

        #[deprecated(
            note = "use `UserAction::BackstopLiquidatePerpPositionsV1` with one explicitly priced position"
        )]
        BackstopLiquidateIsoPerpPosition {
            address: Address,
            position: BackstopLiquidatePerpPositionArgs,
            sub_account_index: Option<u8>,
        } = 62,

        /// Backstop liquidation carrying an explicit takeover price for each perp position.
        BackstopLiquidatePerpPositionsV1 {
            address: Address,
            positions: Vec<BackstopLiquidatePerpPositionArgsV1>,
            sub_account_index: Option<u8>,
        } = 63,
        // Reserved: 64-69

        // Position Operations (70-79)
        /// Move unrealized PnL from a position holding a profit to one holding a
        /// loss, by shifting cost basis between them.
        ///
        /// No fill and no pool: `size` is untouched on both sides, so neither
        /// account's exposure changes, and the pair's total unrealized PnL is
        /// conserved exactly. `amount` is clamped to the smaller of the source's
        /// profit and the destination's loss, so neither position's PnL crosses
        /// zero and value only ever flows from the healthier side to the weaker
        /// one.
        ///
        /// `to_address` follows `Transfer`'s convention, not `SetAccountGroup`'s:
        /// `None` is the sender's own account, `Some(addr)` is that account, and
        /// `to.sub_account_index` is applied **either way**. So a destination of
        /// `(Some(alice), Some(3))` is alice's sub-account 3, which is how a
        /// transfer reaches another owner's sub-account at all.
        TransferUnrealizedPnl {
            from: PerpPositionEndpoint,
            to: PerpPositionEndpoint,
            to_address: Option<Address>,
            amount: PositiveDecimal,
        } = 70,
        // Reserved: 71-255
    }
}

impl<Address> UserAction<Address> {
    /// Whether this action is deprecated and always rejected.
    #[must_use]
    pub fn is_deprecated(&self) -> bool {
        matches!(
            self,
            Self::Deposit { .. }
                | Self::BorrowSpot { .. }
                | Self::CreateSubAccount { .. }
                | Self::TransferToSubAccount { .. }
                | Self::DelegateUser { .. }
                | Self::RevokeDelegation { .. }
                | Self::Withdraw { .. }
                | Self::DepositSpotCollateral { .. }
                | Self::WithdrawSpotCollateral { .. }
                | Self::TransferSpotCollateral { .. }
                | Self::DepositIso { .. }
                | Self::WithdrawIso { .. }
                | Self::DepositToVault { .. }
                | Self::CancelQueuedWithdrawal { .. }
                | Self::DepositToInsuranceFund { .. }
                | Self::DepositToIsoInsuranceFund { .. }
        )
    }
}
