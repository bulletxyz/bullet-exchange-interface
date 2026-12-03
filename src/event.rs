use rust_decimal::Decimal;

use crate::account_state::AccountStateV1;
use crate::decimals::PositiveDecimal;
use crate::time::UnixTimestampMicros;
use crate::types::{
    AssetId, BalanceBucket, BorrowType, ClientOrderId, DegenMarketStatus, DegenSettleReason,
    DegenUnfilledReason, FeeTier, MarginDiscount, MarketId, MarketTradingStatus, OrderId,
    OrderType, RepayType, Side, TakeFromInsuranceFundReason, TradeId, TradingMode,
    TriggerDirection, TriggerOrderId, TriggerPriceCondition, TwapId,
};

#[derive(
    borsh::BorshDeserialize,
    borsh::BorshSerialize,
    serde::Serialize,
    serde::Deserialize,
    PartialEq,
    Clone,
    Debug,
    schemars::JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum VaultDepositStage {
    Released,
    Minted {
        amount_notional: PositiveDecimal,
        shares: PositiveDecimal,
    },
}

#[derive(
    borsh::BorshDeserialize,
    borsh::BorshSerialize,
    serde::Serialize,
    serde::Deserialize,
    PartialEq,
    Clone,
    Debug,
    schemars::JsonSchema,
    strum::AsRefStr,
    strum::Display,
)]
#[serde(rename_all = "snake_case")]
#[schemars(rename = "FillType")]
pub enum FillType {
    Orderbook,
    Liquidation,
    BackstopLiquidation,
    #[serde(rename = "adl")]
    ADL,
}

#[derive(
    borsh::BorshDeserialize,
    borsh::BorshSerialize,
    serde::Serialize,
    serde::Deserialize,
    PartialEq,
    Eq,
    Clone,
    Copy,
    Debug,
    schemars::JsonSchema,
    strum::AsRefStr,
    strum::Display,
)]
#[serde(rename_all = "snake_case")]
#[schemars(rename = "CancelReason")]
pub enum CancelReason {
    // user-initiated
    /// User invoked a cancel action directly (CancelOrders / CancelMarketOrders /
    /// CancelAllOrders / CancelTriggerOrders / CancelTwapOrder)
    UserRequested,
    /// User amended an order (cancel + replace)
    Amended,
    /// User placed orders with replace=true; existing market orders wiped
    Replaced,

    // admin-initiated
    /// AdminAction::CancelOrders / AdminCancelTriggerOrders
    AdminRequested,
    /// Admin pruned the market
    MarketPruned,
    /// Market was halted; resting orders cleared
    MarketHalted,

    // risk-driven
    /// Account undercollateralized — covers cross-margin
    /// (PublicAction::ForceCancelOrders) and iso-margin
    /// (PublicAction::ForceCancelIsoOrders). The cancelled order's margin
    /// mode disambiguates which one fired.
    MarginCall,
    /// User's resting orders cancelled as part of regular liquidation
    /// (public/liquidate_perp_positions, public/liquidate_iso_perp_position)
    Liquidation,
    /// User's resting orders cancelled as part of backstop / insurance-fund
    /// liquidation. Applies to liquidatee and any liquidator whose trigger
    /// orders on that market are cleared during takeover.
    BackstopLiquidation,

    // matching-engine / lifecycle
    /// Reduce-only order auto-canceled because the position it would have
    /// reduced shrank to zero
    ReduceOnlyZeroSize,

    /// A trigger that would have opened/added position was
    /// auto-canceled because a fill made it stale
    OpeningTriggerOrphaned,

    /// Linked TPSL sibling canceled because its pair leg fired, was
    /// rejected, or failed during execution
    TpslSiblingCancelled,

    /// Trigger fired but couldn't execute — no position to close,
    /// post-execution margin failure, no liquidity, or runtime error.
    /// The accompanying RejectTriggerOrder / FailureExecuteTriggerOrder
    /// event in the same tx carries the specific cause.
    TriggerExecutionFailed,

    /// TWAP slice schedule exhausted (next-slice size rounded to zero)
    TwapCompleted,

    /// Order evicted to make room when orderbook hit its capacity limit
    OrderbookOverflow,
}

/// Emitted events are persisted borsh-encoded in the ledger DB, so a variant's fields and position
/// are frozen once released: never change or reorder one, append a `V<n>` successor at the end and
/// emit that instead.
#[derive(
    borsh::BorshDeserialize,
    borsh::BorshSerialize,
    serde::Serialize,
    serde::Deserialize,
    PartialEq,
    Clone,
    Debug,
    schemars::JsonSchema,
    strum::AsRefStr,
    strum::Display,
)]
#[serde(rename_all = "snake_case")]
#[schemars(rename = "Event")]
#[non_exhaustive]
pub enum Event<Address> {
    /// Market initialized
    InitializePerpMarket {
        market_id: MarketId,
        execution_timestamp: UnixTimestampMicros,
    },
    /// Market updated
    UpdateMarket {
        market_id: MarketId,
        execution_timestamp: UnixTimestampMicros,
    },
    /// Market deleted
    DeleteMarket {
        market_id: MarketId,
        execution_timestamp: UnixTimestampMicros,
    },
    /// Borrow lend initialized
    InitializeBorrowLendPool {
        asset_id: AssetId,
        execution_timestamp: UnixTimestampMicros,
    },
    /// Borrow lend updated
    UpdateBorrowLendPool {
        asset_id: AssetId,
        execution_timestamp: UnixTimestampMicros,
    },
    /// Deposit
    Deposit {
        user_address: Address,
        asset_id: AssetId,
        amount: PositiveDecimal,
        amount_notional: PositiveDecimal,
        execution_timestamp: UnixTimestampMicros,
    },
    /// Order placed
    PlaceOrder {
        user_address: Address,
        order_id: OrderId,
        market_id: MarketId,
        price: PositiveDecimal,
        size: PositiveDecimal,
        side: Side,
        order_type: OrderType,
        source: OrderSource,
        execution_timestamp: UnixTimestampMicros,
        client_order_id: Option<ClientOrderId>,
    },
    /// Order canceled
    CancelOrder {
        user_address: Address,
        order_id: OrderId,
        market_id: MarketId,
        execution_timestamp: UnixTimestampMicros,
        client_order_id: Option<ClientOrderId>,
    },
    /// Force cancel orders, occurs when a user's account is at risk
    ForceCancelOrders {
        user_address: Address,
        cancelled_orders: Vec<(MarketId, Vec<OrderId>)>,
        cancelled_trigger_orders: Vec<(MarketId, Vec<TriggerOrderId>)>,
        execution_timestamp: UnixTimestampMicros,
    },
    /// Trigger order created
    CreateTriggerOrder {
        user_address: Address,
        trigger_order_id: TriggerOrderId,
        market_id: MarketId,
        order_price: PositiveDecimal,
        trigger_price: PositiveDecimal,
        trigger_direction: TriggerDirection,
        price_condition: TriggerPriceCondition,
        size: Option<PositiveDecimal>,
        side: Side,
        order_type: OrderType,
        execution_timestamp: UnixTimestampMicros,
    },
    /// Trigger order activated for execution
    ActivateTriggerOrder {
        trigger_order_id: TriggerOrderId,
        market_id: MarketId,
        price_condition: TriggerPriceCondition,
        execution_timestamp: UnixTimestampMicros,
    },
    /// Edit existing trigger order active / inactive
    EditTriggerOrder {
        user_address: Address,
        trigger_order_id: TriggerOrderId,
        size_added: Option<PositiveDecimal>,
        execution_timestamp: UnixTimestampMicros,
    },
    /// Active trigger order executed from queue
    TryExecuteTriggerOrder {
        user_address: Address,
        trigger_order_id: TriggerOrderId,
        execution_timestamp: UnixTimestampMicros,
    },
    /// Active trigger order successfully executed
    SuccessfulExecuteTriggerOrder {
        user_address: Address,
        trigger_order_id: TriggerOrderId,
        market_id: MarketId,
        order_price: PositiveDecimal,
        trigger_price: PositiveDecimal,
        trigger_direction: TriggerDirection,
        price_condition: TriggerPriceCondition,
        executed_size: PositiveDecimal,
        side: Side,
        order_type: OrderType,
        execution_timestamp: UnixTimestampMicros,
    },
    FailureExecuteTriggerOrder {
        user_address: Address,
        trigger_order_id: TriggerOrderId,
        reason: String,
        execution_timestamp: UnixTimestampMicros,
    },
    /// Trigger order cancelled (active / inactive)
    CancelTriggerOrder {
        user_address: Address,
        trigger_order_id: TriggerOrderId,
        market_id: MarketId,
        execution_timestamp: UnixTimestampMicros,
    },
    /// Active trigger order rejected while trying to be executed
    RejectTriggerOrder {
        user_address: Address,
        trigger_order_id: TriggerOrderId,
        reason: String,
        execution_timestamp: UnixTimestampMicros,
    },
    /// Trigger order being executed reactivated
    ReactivateTriggerOrder {
        user_address: Address,
        trigger_order_id: TriggerOrderId,
        reason: String,
        execution_timestamp: UnixTimestampMicros,
    },
    /// Twap order created
    CreateTwapOrder {
        user_address: Address,
        twap_id: TwapId,
        market_id: MarketId,
        total_size: PositiveDecimal,
        total_duration_seconds: u64,
        side: Side,
        reduce_only: bool,
    },
    /// Twap order successfully executed
    SuccessfulExecuteTwapOrder {
        user_address: Address,
        twap_id: TwapId,
        market_id: MarketId,
        order_price: PositiveDecimal,
        executed_size: PositiveDecimal,
        side: Side,
        order_type: OrderType,
        execution_timestamp: UnixTimestampMicros,
    },
    /// Active twap order rejected while trying to be executed
    RejectTwapOrder {
        user_address: Address,
        twap_id: TwapId,
        reason: String,
        execution_timestamp: UnixTimestampMicros,
    },
    /// Whole twap order cancelled
    CancelTwap {
        user_address: Address,
        twap_id: TwapId,
        execution_timestamp: UnixTimestampMicros,
    },

    /// deprecated - use UpdatePremiumIndexV1 instead
    UpdatePremiumIndex {
        market_id: MarketId,
        premium_index: Decimal,
        execution_timestamp: UnixTimestampMicros,
    },
    /// Premium Index Update Failed
    UpdatePremiumIndexFailed {
        market_id: MarketId,
        error: String,
        execution_timestamp: UnixTimestampMicros,
    },
    /// Funding Rate Updated
    UpdateFundingRate {
        market_id: MarketId,
        funding_rate: Decimal,
        execution_timestamp: UnixTimestampMicros,
    },
    /// Funding Rate Update Failed
    UpdateFundingRateFailed {
        market_id: MarketId,
        error: String,
        execution_timestamp: UnixTimestampMicros,
    },
    /// Funding Rate Applied
    ApplyFundingRate {
        user_address: Address,
        market_id: MarketId,
        funding_applied: Decimal,
        execution_timestamp: UnixTimestampMicros,
    },
    /// Funding Rate Application Failed
    ApplyFundingRateFailed {
        user_address: Address,
        error: String,
        execution_timestamp: UnixTimestampMicros,
    },
    /// Oracle Price Updated
    UpdateOraclePrice {
        asset_id: AssetId,
        oracle_price: PositiveDecimal,
        publish_timestamp: UnixTimestampMicros,
        execution_timestamp: UnixTimestampMicros,
    },
    /// Mark Price Updated
    UpdateMarkPrice {
        market_id: MarketId,
        median_cex_price: PositiveDecimal,
        diff_ema: Decimal,
        publish_timestamp: UnixTimestampMicros,
        execution_timestamp: UnixTimestampMicros,
    },
    /// Price Update Failed
    UpdateOraclePriceFailed {
        asset_id: AssetId,
        error: String,
        execution_timestamp: UnixTimestampMicros,
    },
    /// Mark Price Update Failed
    UpdateMarkPriceFailed {
        market_id: MarketId,
        error: String,
        execution_timestamp: UnixTimestampMicros,
    },
    Borrow {
        user_address: Address,
        asset_id: AssetId,
        amount: PositiveDecimal,
        borrow_type: BorrowType,
        execution_timestamp: UnixTimestampMicros,
    },
    RepayBorrow {
        user_address: Address,
        asset_id: AssetId,
        amount: PositiveDecimal,
        repay_type: RepayType,
        execution_timestamp: UnixTimestampMicros,
    },
    /// Idle USDC netted against the account's USDC liability. No longer emitted; kept so stored
    /// events still decode.
    UsdcUnrealizedLossBorrowRebalance {
        user_address: Address,
        cached_unrealized_loss: PositiveDecimal,
        internal_repayment: PositiveDecimal,
        execution_timestamp: UnixTimestampMicros,
    },
    Withdraw {
        user_address: Address,
        asset_id: AssetId,
        amount: PositiveDecimal,
        amount_notional: PositiveDecimal,
        fee: PositiveDecimal,
        execution_timestamp: UnixTimestampMicros,
    },
    Trade {
        user_address: Address,
        market_id: MarketId,
        price: PositiveDecimal,
        size: PositiveDecimal,
        side: Side,
        order_id: OrderId,
        is_maker: bool,
        is_full_fill: bool,
        realized_pnl: Decimal,
        fee: Decimal,
        net_fee: PositiveDecimal, /* Taker fee netted against maker rebate. For perps this is
                                   * USDC, for spot it is in the maker's collateral asset */
        trade_id: TradeId,
        is_liquidation: bool,
        client_order_id: Option<ClientOrderId>,
        execution_timestamp: UnixTimestampMicros,
        fee_asset: AssetId,
    },
    ForceSettlePerpPosition {
        user_address: Address,
        market_id: MarketId,
        price: PositiveDecimal,
        size: PositiveDecimal,
        side: Side,
        realized_pnl: Decimal,
        execution_timestamp: UnixTimestampMicros,
    },
    CleanupUserMarketState {
        user_address: Address,
        market_id: MarketId,
        execution_timestamp: UnixTimestampMicros,
    },
    LiquidateBorrowLendLiability {
        liquidatee_address: Address,
        liquidator_address: Address,
        liability_asset_id: AssetId,
        collateral_asset_id: AssetId,
        liability_oracle_price: PositiveDecimal,
        liability_size: PositiveDecimal,
        collateral_size: PositiveDecimal,
        liquidator_reward: PositiveDecimal,
        protocol_reward: PositiveDecimal,
        execution_timestamp: UnixTimestampMicros,
    },
    BackstopLiquidatePerpPosition {
        liquidatee_address: Address,
        liquidator_address: Address,
        market_id: MarketId,
        mark_price: PositiveDecimal,
        size: PositiveDecimal,
        side: Side,
        realized_pnl: Decimal,
        liquidator_reward: PositiveDecimal,
        protocol_reward: PositiveDecimal,
        execution_timestamp: UnixTimestampMicros,
    },
    BackstopLiquidatePerp {
        liquidatee_address: Address,
        liquidator_address: Address,
        liquidator_reward: PositiveDecimal,
        protocol_reward: PositiveDecimal,
        liquidation_loss: Decimal,
        execution_timestamp: UnixTimestampMicros,
    },
    AutoDeleverage {
        user: Address,
        counterparty: Address,
        market_id: MarketId,
        fill_price: PositiveDecimal,
        size: PositiveDecimal,
        user_realized_pnl: Decimal,
        counterparty_realized_pnl: Decimal,
        execution_timestamp: UnixTimestampMicros,
    },
    UpdateReduceOnlyLimitOrder {
        user_address: Address,
        order_id: OrderId,
        market_id: MarketId,
        previous_size: PositiveDecimal,
        new_size: PositiveDecimal,
        execution_timestamp: UnixTimestampMicros,
    },
    BootOrder {
        user_address: Address,
        order_id: OrderId,
        market_id: MarketId,
        execution_timestamp: UnixTimestampMicros,
    },
    AccrueInterestOnBorrowLend {
        asset_id: AssetId,
        utilization_rate: PositiveDecimal,
        time_elapsed: u64,
        borrow_rate: PositiveDecimal,
        prev_cumulative_borrow_rate: PositiveDecimal,
        new_cumulative_borrow_rate: PositiveDecimal,
        prev_cumulative_deposit_rate: PositiveDecimal,
        new_cumulative_deposit_rate: PositiveDecimal,
        new_debt: PositiveDecimal,
        protocol_reward: PositiveDecimal,
        execution_timestamp: UnixTimestampMicros,
    },
    InitializeSpotMarket {
        market_id: MarketId,
        execution_timestamp: UnixTimestampMicros,
    },
    /// Deposit
    DepositVault {
        vault_address: Address,
        user_address: Address,
        asset_id: AssetId,
        amount: PositiveDecimal,
        amount_notional: PositiveDecimal,
        shares: PositiveDecimal,
        execution_timestamp: UnixTimestampMicros,
    },
    /// Withdraw
    QueueWithdrawVault {
        vault_address: Address,
        user_address: Address,
        shares: PositiveDecimal,
        execution_timestamp: UnixTimestampMicros,
    },
    /// Withdraw
    ProcessWithdrawVault {
        vault_address: Address,
        user_address: Address,
        shares: PositiveDecimal,
        amount: PositiveDecimal,
        asset_id: AssetId,
        execution_timestamp: UnixTimestampMicros,
    },
    CollectVaultFees {
        vault_address: Address,
        high_watermark: PositiveDecimal,
        shares_minted_to_leader: PositiveDecimal,
        execution_timestamp: UnixTimestampMicros,
    },
    DepositSpotCollateral {
        user_address: Address,
        asset_id: AssetId,
        amount: PositiveDecimal,
        execution_timestamp: UnixTimestampMicros,
    },
    // deprecated - can't be removed since used in old slots and discriminators have to stay
    // constant
    WithdrawSpotCollateral {
        user_address: Address,
        asset_id: AssetId,
        amount: PositiveDecimal,
        execution_timestamp: UnixTimestampMicros,
    },
    HaltPerpMarket {
        market_id: MarketId,
        settlement_price: PositiveDecimal,
        execution_timestamp: UnixTimestampMicros,
    },
    HaltSpotMarket {
        market_id: MarketId,
        execution_timestamp: UnixTimestampMicros,
    },
    UnhaltPerpMarket {
        market_id: MarketId,
        execution_timestamp: UnixTimestampMicros,
    },
    UnhaltSpotMarket {
        market_id: MarketId,
        execution_timestamp: UnixTimestampMicros,
    },
    HaltBorrowLendPool {
        asset_id: AssetId,
        execution_timestamp: UnixTimestampMicros,
    },
    UnhaltBorrowLendPool {
        asset_id: AssetId,
        execution_timestamp: UnixTimestampMicros,
    },
    AdminAddTradingCredits {
        user_address: Address,
        amount: PositiveDecimal,
        execution_timestamp: UnixTimestampMicros,
    },
    AdminRemoveTradingCredits {
        user_address: Address,
        amount: PositiveDecimal,
        execution_timestamp: UnixTimestampMicros,
    },
    UseTradingCredits {
        user_address: Address,
        amount: PositiveDecimal,
        execution_timestamp: UnixTimestampMicros,
    },
    /// deprecated - use ClaimReferralRewardsV1 instead
    ClaimReferralRewards {
        address: Address,
        amount_claimed: PositiveDecimal,
        total_rewards: PositiveDecimal,
    },
    UpdateUserFeeTier {
        user_address: Address,
        fee_tier: FeeTier,
        execution_timestamp: UnixTimestampMicros,
    },
    UpdateUserFeeDiscountBps {
        user_address: Address,
        fee_discount_bps: u16,
        execution_timestamp: UnixTimestampMicros,
    },
    WithdrawSpotCollateralV2 {
        user_address: Address,
        asset_id: AssetId,
        amount: PositiveDecimal,
        execution_timestamp: UnixTimestampMicros,
        fee: PositiveDecimal,
    },
    /// Asset is deleted.
    DeleteAsset {
        asset_id: AssetId,
        execution_timestamp: UnixTimestampMicros,
    },
    /// Trigger Orders are pending and should be executed.
    PendingTriggerOrders {
        market_id: MarketId,
        execution_timestamp: UnixTimestampMicros,
    },
    DelegateUser {
        delegator: Address,
        delegate: Address,
        name: String,
        execution_timestamp: UnixTimestampMicros,
    },
    RevokeDelegation {
        delegator: Address,
        delegate: Address,
        execution_timestamp: UnixTimestampMicros,
    },
    AdminRevokeDelegation {
        delegator: Address,
        delegate: Address,
        execution_timestamp: UnixTimestampMicros,
    },
    AdminDeleteDelegateConfig {
        delegator: Address,
        delegate: Address,
        name: String,
        execution_timestamp: UnixTimestampMicros,
    },
    DepositIso {
        user_address: Address,
        market_id: MarketId,
        amount: PositiveDecimal,
        execution_timestamp: UnixTimestampMicros,
    },
    WithdrawIso {
        user_address: Address,
        market_id: MarketId,
        amount: PositiveDecimal,
        fee: PositiveDecimal,
        execution_timestamp: UnixTimestampMicros,
    },
    /// Deprecated with the insurance fund; no longer emitted, kept for decoding.
    TakeFromInsuranceFund {
        reason: TakeFromInsuranceFundReason,
        amount: PositiveDecimal,
        execution_timestamp: UnixTimestampMicros,
    },
    DelegateUserV1 {
        delegator: Address,
        delegate: Address,
        name: String,
        expires_at: Option<UnixTimestampMicros>,
        flags: u32,
        execution_timestamp: UnixTimestampMicros,
    },
    // supersedes Trade; adds cumulative order progress (filled_size, filled_cot, remaining_size)
    TradeV1 {
        user_address: Address,
        market_id: MarketId,
        price: PositiveDecimal,
        size: PositiveDecimal,
        side: Side,
        order_id: OrderId,
        is_maker: bool,
        is_full_fill: bool,
        realized_pnl: Decimal,
        fee: Decimal,
        net_fee: PositiveDecimal,
        trade_id: TradeId,
        client_order_id: Option<ClientOrderId>,
        execution_timestamp: UnixTimestampMicros,
        fee_asset: AssetId,
        fill_type: FillType,
        // None for OTC fills (backstop liquidation, ADL): these originate from a position,
        // not an order, so per-order cumulative progress is undefined. Some(_) for all
        // matching-engine fills.
        cumulative_filled_size: Option<PositiveDecimal>,
        cumulative_filled_cot: Option<PositiveDecimal>,
        // None for OTC fills
        remaining_size: Option<PositiveDecimal>,
    },
    InitializeAssetInfo {
        asset_id: AssetId,
        name: String,
        execution_timestamp: UnixTimestampMicros,
    },
    InitializePerpMarketV1 {
        market_id: MarketId,
        name: String,
        base_asset_id: AssetId,
        execution_timestamp: UnixTimestampMicros,
    },
    InitializeSpotMarketV1 {
        market_id: MarketId,
        name: String,
        base_asset_id: AssetId,
        quote_asset_id: AssetId,
        execution_timestamp: UnixTimestampMicros,
    },
    /// supersedes CancelOrder; adds reason
    CancelOrderV1 {
        user_address: Address,
        order_id: OrderId,
        market_id: MarketId,
        execution_timestamp: UnixTimestampMicros,
        client_order_id: Option<ClientOrderId>,
        reason: CancelReason,
    },
    /// supersedes CancelTriggerOrder; adds reason
    CancelTriggerOrderV1 {
        user_address: Address,
        trigger_order_id: TriggerOrderId,
        market_id: MarketId,
        execution_timestamp: UnixTimestampMicros,
        reason: CancelReason,
    },
    /// supersedes CancelTwap; adds reason
    CancelTwapV1 {
        user_address: Address,
        twap_id: TwapId,
        market_id: MarketId,
        execution_timestamp: UnixTimestampMicros,
        reason: CancelReason,
    },
    UpdateInternalPriceFailed {
        market_id: MarketId,
        error: String,
        execution_timestamp: UnixTimestampMicros,
    },
    /// Replaces previous halt and unhalt events,
    SetMarketTradingStatus {
        market_id: MarketId,
        from_status: MarketTradingStatus,
        to_status: MarketTradingStatus,
        execution_timestamp: UnixTimestampMicros,
    },
    SetMarketTradingStatusFailed {
        market_id: MarketId,
        from_status: MarketTradingStatus,
        to_status: MarketTradingStatus,
        error: String,
        execution_timestamp: UnixTimestampMicros,
    },
    UpdateMarkPriceV1 {
        market_id: MarketId,
        mark_price: PositiveDecimal,
        median_orderbook_price: Option<PositiveDecimal>,
        execution_timestamp: UnixTimestampMicros,
    },
    ActivateTwap {
        market_id: MarketId,
        executes_required: u32,
        execution_timestamp: UnixTimestampMicros,
    },
    UpdatePremiumIndexV1 {
        market_id: MarketId,
        premium_index: Decimal,
        estimated_funding_rate: Decimal,
        execution_timestamp: UnixTimestampMicros,
    },
    /// A `UserAction::Transfer` moved an asset between two account/balance
    /// locations. `fee` is non-zero only for cross-account transfers; `memo`
    /// carries the end-to-end reference.
    Transfer {
        from_address: Address,
        to_address: Address,
        from_balance: BalanceBucket,
        to_balance: BalanceBucket,
        asset_id: AssetId,
        amount: PositiveDecimal,
        fee: PositiveDecimal,
        memo: String,
        execution_timestamp: UnixTimestampMicros,
    },
    /// An account's self-trade group changed. Accounts sharing a group are treated
    /// as a single entity by the self-trade check. `set_by` is the signer: the
    /// MarketStatus or Protocol admin, or, when the account left a group, its
    /// owner, master or vault leader, or a delegate of the account or its master.
    SetAccountGroup {
        user_address: Address,
        set_by: Address,
        from_group: Address,
        to_group: Address,
        execution_timestamp: UnixTimestampMicros,
    },
    /// An on-chain ISO liquidation trigger fired but the orderbook was too thin to fully close the
    /// position; `remaining_size` (absolute) is owed a backstop liquidation, handled by the
    /// off-chain keeper / backstop path.
    IsoLiquidationBackstopOwed {
        user_address: Address,
        market_id: MarketId,
        remaining_size: PositiveDecimal,
        execution_timestamp: UnixTimestampMicros,
    },
    CreateSubAccount {
        sub_account_address: Address,
        master_account_address: Address,
        sub_account_index: u8,
        execution_timestamp: UnixTimestampMicros,
    },
    /// deprecated - use ClaimReferralRewardsV2 instead
    ClaimReferralRewardsV1 {
        address: Address,
        amount_claimed: PositiveDecimal,
        total_rewards: PositiveDecimal,
        execution_timestamp: UnixTimestampMicros,
    },
    /// A legacy orderbook degen open filled: `Side::Bid` is a long,
    /// `Side::Ask` a short; `transferred` is the USDC moved from cross into
    /// the isolated balance before the fill. No longer emitted; kept so stored
    /// events still decode.
    OpenDegenPosition {
        user_address: Address,
        market_id: MarketId,
        size: PositiveDecimal,
        side: Side,
        transferred: PositiveDecimal,
        execution_timestamp: UnixTimestampMicros,
    },
    /// A legacy orderbook degen close executed. `remaining_size` is the
    /// signed position size still open after the IOC (zero for a full close);
    /// `paid_back` is the USDC returned to the cross balance (zero unless the
    /// position ended flat). No longer emitted; kept so stored events still
    /// decode.
    CloseDegenPosition {
        user_address: Address,
        market_id: MarketId,
        closed_size: PositiveDecimal,
        remaining_size: Decimal,
        paid_back: PositiveDecimal,
        execution_timestamp: UnixTimestampMicros,
    },
    /// Supersedes `CreateTwapOrder`; adds the creation timestamp needed for
    /// deterministic history ordering and deduplication.
    CreateTwapOrderV1 {
        user_address: Address,
        twap_id: TwapId,
        market_id: MarketId,
        total_size: PositiveDecimal,
        total_duration_seconds: u64,
        side: Side,
        reduce_only: bool,
        execution_timestamp: UnixTimestampMicros,
    },
    /// Supersedes `SuccessfulExecuteTwapOrder`; adds the slice order ID used
    /// to link the execution to its corresponding trade rows.
    SuccessfulExecuteTwapOrderV1 {
        user_address: Address,
        twap_id: TwapId,
        market_id: MarketId,
        order_id: OrderId,
        order_price: PositiveDecimal,
        executed_size: PositiveDecimal,
        side: Side,
        order_type: OrderType,
        execution_timestamp: UnixTimestampMicros,
    },

    /// An over-bankrupt account was broken down into the central SDL entities. Deliberately not
    /// a fill: nothing was realized, no price was agreed and there is no counterparty.
    SocialDeleverage {
        user_address: Address,
        /// Unweighted cross equity at takeover. The net hole
        equity: Decimal,
        /// Markets whose positions moved to the per-market entity.
        absorbed_markets: Vec<MarketId>,
        /// Claims that changed hands, as (asset, signed amount): positive is a deposit seized
        /// into the asset entity, negative a debt taken on by the liability entity. One entry per
        /// side that moved, never a net of the two, so the list totals what was actually seized
        /// whatever shape the balance was in. An asset can appear more than once - an iso silo's
        /// collateral and a borrow-lend balance are separate seizures.
        seized_assets: Vec<(AssetId, Decimal)>,
        execution_timestamp: UnixTimestampMicros,
    },
    /// Supersedes `ClaimReferralRewardsV1`; adds the asset the rewards were
    /// claimed in.
    ClaimReferralRewardsV2 {
        address: Address,
        asset_id: AssetId,
        amount_claimed: PositiveDecimal,
        total_rewards: PositiveDecimal,
        execution_timestamp: UnixTimestampMicros,
    },
    /// A `UserAction::TransferUnrealizedPnl` moved `amount` of unrealized PnL
    /// from one perp position to another by shifting cost basis.
    ///
    ///
    /// Size and realized PnL don't change, so this event is the only record that cost bases no
    /// longer follow from fills; PnL reconstruction from fills must consume it.
    UnrealizedPnlTransferred {
        from_address: Address,
        from_market_id: MarketId,
        to_address: Address,
        to_market_id: MarketId,
        amount: PositiveDecimal,
        execution_timestamp: UnixTimestampMicros,
    },
    /// Historical account image; no longer emitted. Kept so stored ledger events decode.
    AccountStateV1(AccountStateV1<Address>),
    /// A queued withdrawal was cancelled and its shares returned to the user's holding.
    /// `withdrawal_timestamp` is the time it was queued, which names it within the user's queue.
    CancelQueuedWithdrawVault {
        vault_address: Address,
        user_address: Address,
        withdrawal_timestamp: UnixTimestampMicros,
        shares: PositiveDecimal,
        execution_timestamp: UnixTimestampMicros,
    },
    /// Funding applied with its fee: `funding_applied` is the gross payment (positive = received)
    /// and `fee` the protocol's cut, so the balance moves by `funding_applied - fee`.
    ApplyFundingRateV1 {
        user_address: Address,
        market_id: MarketId,
        funding_applied: Decimal,
        fee: Decimal,
        execution_timestamp: UnixTimestampMicros,
    },
    /// Trading credits moved between an account's cross balance and one of its iso balances. Both
    /// are claims on the PnL pool, so no tokens move and no `Transfer` is emitted for them. For a
    /// degen entry (`DegenQueue(market)`) the backing tokens do move into the
    /// market's custody, and back to the pool only with the credits that survive the position;
    /// the lost ones stay in custody for the vault.
    TransferTradingCredits {
        user_address: Address,
        from_balance: BalanceBucket,
        to_balance: BalanceBucket,
        amount: PositiveDecimal,
        execution_timestamp: UnixTimestampMicros,
    },
    /// A `DegenAction::Open` entered the market's queue; `margin` left the cross balance.
    DegenOpenQueued {
        user_address: Address,
        market_id: MarketId,
        side: Side,
        size: PositiveDecimal,
        margin: PositiveDecimal,
        eligible_run: u64,
        execution_timestamp: UnixTimestampMicros,
    },
    /// A `DegenAction::Close` entered the market's queue.
    DegenCloseQueued {
        user_address: Address,
        market_id: MarketId,
        eligible_run: u64,
        execution_timestamp: UnixTimestampMicros,
    },
    /// A queued open filled against the market's degen vault at the run's oracle price.
    DegenFilled {
        user_address: Address,
        market_id: MarketId,
        side: Side,
        size: PositiveDecimal,
        margin: PositiveDecimal,
        entry_price: PositiveDecimal,
        win_cap: PositiveDecimal,
        run: u64,
        execution_timestamp: UnixTimestampMicros,
    },
    /// A degen position settled against the vault; `user_payout` returned to the cross balance.
    DegenSettled {
        user_address: Address,
        market_id: MarketId,
        reason: DegenSettleReason,
        price: PositiveDecimal,
        user_payout: PositiveDecimal,
        run: u64,
        execution_timestamp: UnixTimestampMicros,
    },
    /// A queued open left the queue unfilled; its margin returned to the cross balance.
    DegenExpired {
        user_address: Address,
        market_id: MarketId,
        margin: PositiveDecimal,
        reason: DegenUnfilledReason,
        execution_timestamp: UnixTimestampMicros,
    },
    /// A deposit into a degen vault is held until the run it mints at.
    DegenVaultDepositQueued {
        vault_address: Address,
        user_address: Address,
        amount: PositiveDecimal,
        eligible_run: u64,
        execution_timestamp: UnixTimestampMicros,
    },
    /// The interest-free loan from the USDC borrow-lend pool to the USDC PnL pool changed by
    /// `amount`: positive when lent, negative when repaid. `outstanding` is the loan after it.
    UsdcPnlPoolLoan {
        amount: Decimal,
        outstanding: PositiveDecimal,
        execution_timestamp: UnixTimestampMicros,
    },
    /// Every `(price, size)` level of one market's book that a transaction changed, with its size
    /// at the end of the transaction; size zero removes the level. Units are the book's own, as
    /// the orderbook-level2 route reports them. One per changed market, after the transaction's
    /// other events, so applying those numbered above a full-depth snapshot's
    /// `x-sov-last-event-number`, in its `x-sov-event-epoch`, reproduces the book.
    UpdateOrderbook {
        market_id: MarketId,
        bids: Vec<(PositiveDecimal, PositiveDecimal)>,
        asks: Vec<(PositiveDecimal, PositiveDecimal)>,
        execution_timestamp: UnixTimestampMicros,
    },
    /// Supersedes `DegenSettled`: `user_payout` includes `bonus`, paid from the market's bonus
    /// pool on a win.
    DegenSettledV1 {
        user_address: Address,
        market_id: MarketId,
        reason: DegenSettleReason,
        price: PositiveDecimal,
        user_payout: PositiveDecimal,
        bonus: PositiveDecimal,
        run: u64,
        execution_timestamp: UnixTimestampMicros,
    },
    /// An admin switched the market's degen book on or to close-only.
    SetDegenMarketStatus {
        market_id: MarketId,
        status: DegenMarketStatus,
        execution_timestamp: UnixTimestampMicros,
    },
    /// A deposit queued by `DegenVaultDepositQueued` left the queue unminted; `amount` went back
    /// to the depositor's exchange account, or to the wallet of a delegate key, as a degen vault
    /// withdrawal does.
    DegenVaultDepositReturned {
        vault_address: Address,
        user_address: Address,
        amount: PositiveDecimal,
        reason: DegenUnfilledReason,
        execution_timestamp: UnixTimestampMicros,
    },
    /// A market's degen book ran at `price`: the oracle update published at `publish_timestamp`.
    /// Everything the run fills or settles follows in the same transaction.
    DegenRun {
        market_id: MarketId,
        run: u64,
        price: PositiveDecimal,
        publish_timestamp: UnixTimestampMicros,
        execution_timestamp: UnixTimestampMicros,
    },
    /// `user_address` paid the vault leader `shares_to_leader` shares as performance fee on their
    /// gain from `fee_reference_nav_per_share` to `nav_per_share` (both USD/share).
    ChargeVaultPerformanceFee {
        vault_address: Address,
        user_address: Address,
        fee_reference_nav_per_share: PositiveDecimal,
        nav_per_share: PositiveDecimal,
        profit_share_percentage: u8,
        shares_to_leader: PositiveDecimal,
        execution_timestamp: UnixTimestampMicros,
    },
    /// PnL and fee applied to a perp balance. Credits paying the fee are explicit because their
    /// availability depends on the shared PnL pool; the remaining fee must move real collateral.
    PerpPaymentSettled {
        user_address: Address,
        market_id: MarketId,
        trading_mode: TradingMode,
        market_trading_mode: TradingMode,
        pnl: Decimal,
        fee: Decimal,
        fee_credits_used: PositiveDecimal,
    },
    PerpProfitSettled {
        user_address: Address,
        balance: BalanceBucket,
        amount: PositiveDecimal,
    },
    PerpLedgerConfigured {
        user_address: Address,
        market_id: MarketId,
        trading_mode: TradingMode,
        max_leverage: u16,
    },
    UserMarginDiscountUpdated {
        user_address: Address,
        margin_discount: MarginDiscount,
    },
    /// A persistence boundary: scaled assets round down and liabilities round up here.
    AccountCommitted { user_address: Address },
    /// Supersedes `UpdateFundingRate`, anchoring the absolute funding accumulator once per market.
    UpdateFundingRateV1 {
        market_id: MarketId,
        funding_rate: Decimal,
        funding_accumulator: Decimal,
        execution_timestamp: UnixTimestampMicros,
    },
    /// Supersedes `AdminRemoveTradingCredits`; the removed total does not determine which
    /// silos were debited because credits that are a position's sole margin are protected.
    AdminRemoveTradingCreditsV1 {
        user_address: Address,
        amount: PositiveDecimal,
        bucket_debits: Vec<(BalanceBucket, PositiveDecimal)>,
        execution_timestamp: UnixTimestampMicros,
    },
    /// Supersedes `SocialDeleverage`, adding the cross scope and pool-capped claims actually seized.
    SocialDeleverageV1 {
        user_address: Address,
        equity: Decimal,
        cross_in_scope: bool,
        absorbed_markets: Vec<MarketId>,
        seized_assets: Vec<(AssetId, Decimal)>,
        unsettled_profit: PositiveDecimal,
        trading_credits: PositiveDecimal,
        execution_timestamp: UnixTimestampMicros,
    },
    TransferV1 {
        from_address: Address,
        to_address: Address,
        from_balance: BalanceBucket,
        to_balance: BalanceBucket,
        asset_id: AssetId,
        amount: PositiveDecimal,
        fee: PositiveDecimal,
        memo: String,
        execution_timestamp: UnixTimestampMicros,
    },
    DepositVaultV1 {
        vault_address: Address,
        user_address: Address,
        asset_id: AssetId,
        amount: PositiveDecimal,
        execution_timestamp: UnixTimestampMicros,
        stage: VaultDepositStage,
    },
    ProcessWithdrawVaultV1 {
        vault_address: Address,
        user_address: Address,
        shares: PositiveDecimal,
        amount: PositiveDecimal,
        asset_id: AssetId,
        execution_timestamp: UnixTimestampMicros,
        /// The vault buckets this one withdrawal drew on.
        source_balances: Vec<(BalanceBucket, PositiveDecimal)>,
        /// Set when the payout credited the depositor's exchange account; a delegate key is
        /// paid to its wallet instead and gets none.
        user_cash_credit: Option<PositiveDecimal>,
    },
    LiquidateBorrowLendLiabilityV1 {
        liquidatee_address: Address,
        liquidator_address: Address,
        liability_asset_id: AssetId,
        collateral_asset_id: AssetId,
        liability_oracle_price: PositiveDecimal,
        liability_size: PositiveDecimal,
        collateral_size: PositiveDecimal,
        liquidator_reward: PositiveDecimal,
        protocol_reward: PositiveDecimal,
        execution_timestamp: UnixTimestampMicros,
        liquidatee_balance_changes: Vec<(AssetId, Decimal)>,
        liquidator_balance_changes: Vec<(AssetId, Decimal)>,
    },
    DegenVaultDepositReturnedV1 {
        vault_address: Address,
        user_address: Address,
        amount: PositiveDecimal,
        reason: DegenUnfilledReason,
        execution_timestamp: UnixTimestampMicros,
        account_credit: bool,
    },
    SpotBalanceUpdated {
        user_address: Address,
        asset_id: AssetId,
        amount: Decimal,
    },
}

impl<Address> Event<Address> {
    pub fn event_key(&self) -> &'static str {
        match self {
            Self::SpotBalanceUpdated { .. } => "Exchange/SpotBalanceUpdated",
            Self::TransferV1 { .. } => "Exchange/TransferV1",
            Self::DepositVaultV1 { .. } => "Exchange/DepositVaultV1",
            Self::ProcessWithdrawVaultV1 { .. } => "Exchange/ProcessWithdrawVaultV1",
            Self::LiquidateBorrowLendLiabilityV1 { .. } => {
                "Exchange/LiquidateBorrowLendLiabilityV1"
            }
            Self::DegenVaultDepositReturnedV1 { .. } => "Exchange/DegenVaultDepositReturnedV1",

            Self::UpdateFundingRateV1 { .. } => "Exchange/UpdateFundingRateV1",
            Self::AdminRemoveTradingCreditsV1 { .. } => "Exchange/AdminRemoveTradingCreditsV1",
            Self::SocialDeleverageV1 { .. } => "Exchange/SocialDeleverageV1",
            Self::PerpPaymentSettled { .. } => "Exchange/PerpPaymentSettled",
            Self::PerpProfitSettled { .. } => "Exchange/PerpProfitSettled",
            Self::PerpLedgerConfigured { .. } => "Exchange/PerpLedgerConfigured",
            Self::UserMarginDiscountUpdated { .. } => "Exchange/UserMarginDiscountUpdated",
            Self::AccountCommitted { .. } => "Exchange/AccountCommitted",
            Self::AccountStateV1(_) => "Exchange/AccountStateV1",
            Self::AccrueInterestOnBorrowLend { .. } => "Exchange/AccrueInterestOnBorrowLend",
            Self::ActivateTriggerOrder { .. } => "Exchange/ActivateTriggerOrder",
            Self::ActivateTwap { .. } => "Exchange/ActivateTwap",
            Self::AdminAddTradingCredits { .. } => "Exchange/AdminAddTradingCredits",
            Self::AdminDeleteDelegateConfig { .. } => "Exchange/AdminDeleteDelegateConfig",
            Self::AdminRemoveTradingCredits { .. } => "Exchange/AdminRemoveTradingCredits",
            Self::AdminRevokeDelegation { .. } => "Exchange/AdminRevokeDelegation",
            Self::ApplyFundingRate { .. } => "Exchange/ApplyFundingRate",
            Self::ApplyFundingRateV1 { .. } => "Exchange/ApplyFundingRateV1",
            Self::ApplyFundingRateFailed { .. } => "Exchange/ApplyFundingRateFailed",
            Self::AutoDeleverage { .. } => "Exchange/AutoDeleverage",
            Self::BackstopLiquidatePerp { .. } => "Exchange/BackstopLiquidatePerp",
            Self::BackstopLiquidatePerpPosition { .. } => "Exchange/BackstopLiquidatePerpPosition",
            Self::BootOrder { .. } => "Exchange/BootOrder",
            Self::SocialDeleverage { .. } => "Exchange/SocialDeleverage",
            Self::Borrow { .. } => "Exchange/Borrow",
            Self::CancelOrder { .. } => "Exchange/CancelOrder",
            Self::CancelOrderV1 { .. } => "Exchange/CancelOrderV1",
            Self::CancelQueuedWithdrawVault { .. } => "Exchange/CancelQueuedWithdrawVault",
            Self::CancelTriggerOrder { .. } => "Exchange/CancelTriggerOrder",
            Self::CancelTriggerOrderV1 { .. } => "Exchange/CancelTriggerOrderV1",
            Self::CancelTwap { .. } => "Exchange/CancelTwap",
            Self::CancelTwapV1 { .. } => "Exchange/CancelTwapV1",
            Self::ClaimReferralRewards { .. } => "Exchange/ClaimReferralRewards",
            Self::ClaimReferralRewardsV1 { .. } => "Exchange/ClaimReferralRewardsV1",
            Self::ClaimReferralRewardsV2 { .. } => "Exchange/ClaimReferralRewardsV2",
            Self::CleanupUserMarketState { .. } => "Exchange/CleanupUserMarketState",
            Self::ChargeVaultPerformanceFee { .. } => "Exchange/ChargeVaultPerformanceFee",
            Self::CloseDegenPosition { .. } => "Exchange/CloseDegenPosition",
            Self::DegenOpenQueued { .. } => "Exchange/DegenOpenQueued",
            Self::DegenCloseQueued { .. } => "Exchange/DegenCloseQueued",
            Self::DegenFilled { .. } => "Exchange/DegenFilled",
            Self::DegenSettled { .. } => "Exchange/DegenSettled",
            Self::DegenSettledV1 { .. } => "Exchange/DegenSettledV1",
            Self::DegenExpired { .. } => "Exchange/DegenExpired",
            Self::DegenVaultDepositQueued { .. } => "Exchange/DegenVaultDepositQueued",
            Self::SetDegenMarketStatus { .. } => "Exchange/SetDegenMarketStatus",
            Self::DegenVaultDepositReturned { .. } => "Exchange/DegenVaultDepositReturned",
            Self::DegenRun { .. } => "Exchange/DegenRun",
            Self::CollectVaultFees { .. } => "Exchange/CollectVaultFees",
            Self::CreateSubAccount { .. } => "Exchange/CreateSubAccount",
            Self::CreateTriggerOrder { .. } => "Exchange/CreateTriggerOrder",
            Self::CreateTwapOrder { .. } => "Exchange/CreateTwapOrder",
            Self::CreateTwapOrderV1 { .. } => "Exchange/CreateTwapOrderV1",
            Self::DelegateUser { .. } => "Exchange/DelegateUser",
            Self::DelegateUserV1 { .. } => "Exchange/DelegateUserV1",
            Self::DeleteAsset { .. } => "Exchange/DeleteAsset",
            Self::DeleteMarket { .. } => "Exchange/DeleteMarket",
            Self::Deposit { .. } => "Exchange/Deposit",
            Self::DepositIso { .. } => "Exchange/DepositIso",
            Self::DepositSpotCollateral { .. } => "Exchange/DepositSpotCollateral",
            Self::DepositVault { .. } => "Exchange/DepositVault",
            Self::EditTriggerOrder { .. } => "Exchange/EditTriggerOrder",
            Self::FailureExecuteTriggerOrder { .. } => "Exchange/FailureExecuteTriggerOrder",
            Self::ForceCancelOrders { .. } => "Exchange/ForceCancelOrders",
            Self::ForceSettlePerpPosition { .. } => "Exchange/ForceSettlePerpPosition",
            Self::HaltBorrowLendPool { .. } => "Exchange/HaltBorrowLendPool",
            Self::HaltPerpMarket { .. } => "Exchange/HaltPerpMarket",
            Self::HaltSpotMarket { .. } => "Exchange/HaltSpotMarket",
            Self::InitializeAssetInfo { .. } => "Exchange/InitializeAssetInfo",
            Self::InitializeBorrowLendPool { .. } => "Exchange/InitializeBorrowLendPool",
            Self::InitializePerpMarket { .. } => "Exchange/InitializePerpMarket",
            Self::InitializePerpMarketV1 { .. } => "Exchange/InitializePerpMarketV1",
            Self::InitializeSpotMarket { .. } => "Exchange/InitializeSpotMarket",
            Self::InitializeSpotMarketV1 { .. } => "Exchange/InitializeSpotMarketV1",
            Self::IsoLiquidationBackstopOwed { .. } => "Exchange/IsoLiquidationBackstopOwed",
            Self::LiquidateBorrowLendLiability { .. } => "Exchange/LiquidateBorrowLendLiability",
            Self::OpenDegenPosition { .. } => "Exchange/OpenDegenPosition",
            Self::PendingTriggerOrders { .. } => "Exchange/PendingTriggerOrders",
            Self::PlaceOrder { .. } => "Exchange/PlaceOrder",
            Self::ProcessWithdrawVault { .. } => "Exchange/ProcessWithdrawVault",
            Self::QueueWithdrawVault { .. } => "Exchange/QueueWithdrawVault",
            Self::ReactivateTriggerOrder { .. } => "Exchange/ReactivateTriggerOrder",
            Self::RejectTriggerOrder { .. } => "Exchange/RejectTriggerOrder",
            Self::RejectTwapOrder { .. } => "Exchange/RejectTwapOrder",
            Self::RepayBorrow { .. } => "Exchange/RepayBorrow",
            Self::RevokeDelegation { .. } => "Exchange/RevokeDelegation",
            Self::SetAccountGroup { .. } => "Exchange/SetAccountGroup",
            Self::SetMarketTradingStatus { .. } => "Exchange/SetMarketTradingStatus",
            Self::SetMarketTradingStatusFailed { .. } => "Exchange/SetMarketsTradingStatusFailed",
            Self::SuccessfulExecuteTriggerOrder { .. } => "Exchange/SuccessfulExecuteTriggerOrder",
            Self::SuccessfulExecuteTwapOrder { .. } => "Exchange/SuccessfulExecuteTwapOrder",
            Self::SuccessfulExecuteTwapOrderV1 { .. } => "Exchange/SuccessfulExecuteTwapOrderV1",
            Self::TakeFromInsuranceFund { .. } => "Exchange/TakeFromInsuranceFund",
            Self::Trade { .. } => "Exchange/Trade",
            Self::TradeV1 { .. } => "Exchange/TradeV1",
            Self::Transfer { .. } => "Exchange/Transfer",
            Self::TransferTradingCredits { .. } => "Exchange/TransferTradingCredits",
            Self::TryExecuteTriggerOrder { .. } => "Exchange/TryExecuteTriggerOrder",
            Self::UnhaltBorrowLendPool { .. } => "Exchange/UnhaltBorrowLendPool",
            Self::UnrealizedPnlTransferred { .. } => "Exchange/UnrealizedPnlTransferred",
            Self::UnhaltPerpMarket { .. } => "Exchange/UnhaltPerpMarket",
            Self::UnhaltSpotMarket { .. } => "Exchange/UnhaltSpotMarket",
            Self::UpdateBorrowLendPool { .. } => "Exchange/UpdateBorrowLendPool",
            Self::UpdateFundingRate { .. } => "Exchange/UpdateFundingRate",
            Self::UpdateFundingRateFailed { .. } => "Exchange/UpdateFundingRateFailed",
            Self::UpdateInternalPriceFailed { .. } => "Exchange/UpdateInternalPriceFailed",
            Self::UpdateMarkPrice { .. } => "Exchange/UpdateMarkPrice",
            Self::UpdateMarkPriceFailed { .. } => "Exchange/UpdateMarkPriceFailed",
            Self::UpdateMarkPriceV1 { .. } => "Exchange/UpdateMarkPriceV1",
            Self::UpdateMarket { .. } => "Exchange/UpdateMarket",
            Self::UpdateOraclePrice { .. } => "Exchange/UpdateOraclePrice",
            Self::UpdateOrderbook { .. } => "Exchange/UpdateOrderbook",
            Self::UpdateOraclePriceFailed { .. } => "Exchange/UpdateOraclePriceFailed",
            Self::UpdatePremiumIndex { .. } => "Exchange/UpdatePremiumIndex",
            Self::UpdatePremiumIndexFailed { .. } => "Exchange/UpdatePremiumIndexFailed",
            Self::UpdatePremiumIndexV1 { .. } => "Exchange/UpdatePremiumIndexV1",
            Self::UpdateReduceOnlyLimitOrder { .. } => "Exchange/UpdateReduceOnlyLimitOrder",
            Self::UpdateUserFeeDiscountBps { .. } => "Exchange/UpdateUserFeeDiscountBps",
            Self::UpdateUserFeeTier { .. } => "Exchange/UpdateUserFeeTier",
            Self::UsdcPnlPoolLoan { .. } => "Exchange/UsdcPnlPoolLoan",
            Self::UsdcUnrealizedLossBorrowRebalance { .. } => {
                "Exchange/UsdcUnrealizedLossBorrowRebalance"
            }
            Self::UseTradingCredits { .. } => "Exchange/UseTradingCredits",
            Self::Withdraw { .. } => "Exchange/Withdraw",
            Self::WithdrawIso { .. } => "Exchange/WithdrawIso",
            Self::WithdrawSpotCollateral { .. } => "Exchange/WithdrawSpotCollateral",
            Self::WithdrawSpotCollateralV2 { .. } => "Exchange/WithdrawSpotCollateralV2",
        }
    }
}

crate::define_simple_enum!(OrderSource {
    Admin,
    Liquidate,
    User,
    Trigger,
    Twap
});

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::Event;
    use crate::decimals::PositiveDecimal;
    use crate::time::UnixTimestampMicros;
    use crate::types::{MarketId, OrderId, OrderType, Side, TwapId};

    #[test]
    fn create_twap_order_v1_serializes_execution_timestamp() {
        let event = Event::CreateTwapOrderV1 {
            user_address: "user",
            twap_id: TwapId(1),
            market_id: MarketId(2),
            total_size: PositiveDecimal::ONE,
            total_duration_seconds: 60,
            side: Side::Bid,
            reduce_only: false,
            execution_timestamp: UnixTimestampMicros::from_micros(123),
        };

        let serialized = serde_json::to_value(&event).expect("TWAP create event should serialize");

        assert_eq!(event.event_key(), "Exchange/CreateTwapOrderV1");
        assert_eq!(
            serialized["create_twap_order_v1"]["execution_timestamp"],
            123
        );
    }

    #[test]
    fn successful_execute_twap_order_v1_exposes_slice_order_id() {
        let event = Event::SuccessfulExecuteTwapOrderV1 {
            user_address: "user",
            twap_id: TwapId(1),
            market_id: MarketId(2),
            order_id: OrderId(3),
            order_price: PositiveDecimal::ONE,
            executed_size: PositiveDecimal::ONE,
            side: Side::Bid,
            order_type: OrderType::FillOrKill,
            execution_timestamp: UnixTimestampMicros::from_micros(123),
        };

        assert_eq!(event.event_key(), "Exchange/SuccessfulExecuteTwapOrderV1");
        assert_eq!(
            serde_json::to_value(event).expect("TWAP execute V1 event should serialize"),
            json!({
                "successful_execute_twap_order_v1": {
                    "user_address": "user",
                    "twap_id": 1,
                    "market_id": 2,
                    "order_id": 3,
                    "order_price": "1",
                    "executed_size": "1",
                    "side": "bid",
                    "order_type": "fill_or_kill",
                    "execution_timestamp": 123
                }
            })
        );
    }
}
