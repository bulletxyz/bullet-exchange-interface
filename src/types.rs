//! Simple types and enums.

pub use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::string::CustomString;
use crate::{define_enum, define_simple_enum, define_simple_type};

pub const RESERVED_ORDER_ID: OrderId = OrderId(0); // 0 is reserved for OTC (liquidation) orders
pub const RESERVED_TRADE_ID: TradeId = TradeId(0); // 0 is reserved for force settlement of positions

define_simple_type!(OrderId(u64));
impl OrderId {
    pub fn reserved() -> Self {
        RESERVED_ORDER_ID
    }

    pub fn first_non_reserved() -> Self {
        Self(RESERVED_ORDER_ID.0 + 1)
    }

    pub fn is_reserved(&self) -> bool {
        self.0 == RESERVED_ORDER_ID.0
    }
}

define_simple_type!(TradeId(u64));
impl TradeId {
    pub fn reserved() -> Self {
        RESERVED_TRADE_ID
    }

    pub fn first_non_reserved() -> Self {
        Self(RESERVED_TRADE_ID.0 + 1)
    }

    pub fn is_reserved(&self) -> bool {
        self.0 == RESERVED_TRADE_ID.0
    }
}

define_simple_type!(TriggerOrderId(u64));
define_simple_type!(TwapId(u64));
define_simple_type!(ClientOrderId(u64));
define_enum! {
    enum OrderIdKind {
        Server(OrderId)  = 0,
        Client(ClientOrderId) = 1,
    }
}
define_simple_type!(AssetId(u16));

define_simple_type!(MarketId(u16));
impl MarketId {
    // Hard-coded legacy edge cases. Arms stay in ascending range order to match the market ID
    // allocations, so don't merge equal-bodied arms.
    #[allow(clippy::match_same_arms)]
    pub fn kind(&self) -> MarketKind {
        use MarketKind::*;
        match self.0 {
            0..10_000 => CryptoPerp,
            10_000..20_000 => Spot,
            20_000..20_003 => RwaPerpCommodities,
            20_003..20_007 => RwaPerpUsEquity, // SPCX, MU, SNDK, TSLA,
            20_007 => RwaPerpKrEquity,         // SKHYNIX
            20_008..21_000 => RwaPerpCommodities,
            21_000..22_000 => RwaPerpUsEquity,
            22_000..23_000 => RwaPerpKrEquity,
            23_000..24_000 => RwaPerpJpEquity,
            24_000..25_000 => RwaPerpHkEquity,
            25_000..26_000 => RwaPerpUsEquityIndices,
            26_000..27_000 => RwaPerpJpEquityIndices,
            27_000..28_000 => RwaPerpHkEquityIndices,
            28_000..29_000 => RwaPerpPreIpo,
            29_000.. => RwaPerpCnEquity,
        }
    }
}

define_simple_enum!(MarketKind{ CryptoPerp = 0, Spot = 1, RwaPerpCommodities = 2, RwaPerpUsEquity = 3, RwaPerpKrEquity = 4, RwaPerpJpEquity = 5, RwaPerpHkEquity = 6, RwaPerpUsEquityIndices = 7, RwaPerpJpEquityIndices = 8, RwaPerpHkEquityIndices = 9, RwaPerpPreIpo = 10, RwaPerpCnEquity = 11 });

impl MarketKind {
    /// True for every real-world-asset perp kind (commodities, equities across
    /// regions, equity indices, pre-IPO).
    ///
    /// Exhaustive on purpose: a new `MarketKind` won't compile until classified here.
    pub fn is_rwa_perp(&self) -> bool {
        match self {
            MarketKind::CryptoPerp | MarketKind::Spot => false,
            MarketKind::RwaPerpCommodities
            | MarketKind::RwaPerpUsEquity
            | MarketKind::RwaPerpKrEquity
            | MarketKind::RwaPerpJpEquity
            | MarketKind::RwaPerpHkEquity
            | MarketKind::RwaPerpUsEquityIndices
            | MarketKind::RwaPerpJpEquityIndices
            | MarketKind::RwaPerpHkEquityIndices
            | MarketKind::RwaPerpPreIpo
            | MarketKind::RwaPerpCnEquity => true,
        }
    }

    /// The unit a perp of this kind is priced in: oracle, mark and book. `None` for spot,
    /// whose price is in its own quote asset.
    ///
    /// Exhaustive on purpose: a new `MarketKind` won't compile until classified here.
    pub fn quote_unit(&self) -> Option<QuoteUnit> {
        match self {
            MarketKind::Spot => None,
            MarketKind::CryptoPerp => Some(QuoteUnit::Usdt),
            MarketKind::RwaPerpCommodities
            | MarketKind::RwaPerpUsEquity
            | MarketKind::RwaPerpKrEquity
            | MarketKind::RwaPerpJpEquity
            | MarketKind::RwaPerpHkEquity
            | MarketKind::RwaPerpUsEquityIndices
            | MarketKind::RwaPerpJpEquityIndices
            | MarketKind::RwaPerpHkEquityIndices
            | MarketKind::RwaPerpPreIpo
            | MarketKind::RwaPerpCnEquity => Some(QuoteUnit::Usd),
        }
    }

    pub fn is_any_perp(&self) -> bool {
        match self {
            MarketKind::CryptoPerp
            | MarketKind::RwaPerpCommodities
            | MarketKind::RwaPerpUsEquity
            | MarketKind::RwaPerpKrEquity
            | MarketKind::RwaPerpJpEquity
            | MarketKind::RwaPerpHkEquity
            | MarketKind::RwaPerpUsEquityIndices
            | MarketKind::RwaPerpJpEquityIndices
            | MarketKind::RwaPerpHkEquityIndices
            | MarketKind::RwaPerpPreIpo
            | MarketKind::RwaPerpCnEquity => true,
            MarketKind::Spot => false,
        }
    }

    pub fn is_crypto_perp(&self) -> bool {
        matches!(self, MarketKind::CryptoPerp)
    }

    pub fn is_spot(&self) -> bool {
        matches!(self, MarketKind::Spot)
    }
}

/// The unit a price is quoted in. USDT trades a few basis points off the dollar, so a price
/// crosses from one to the other only through [`QuoteUnit::convert`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum QuoteUnit {
    Usd,
    Usdt,
}

/// Lowest USDT/USD rate accepted for a conversion: 0.97. A rate outside the band is a broken feed
/// or a broken peg and is refused, never clamped. Zero, an oracle not yet published, is outside it.
pub const USDT_USD_MIN: Decimal = Decimal::from_parts(97, 0, 0, false, 2);
/// Highest USDT/USD rate accepted for a conversion: 1.03.
pub const USDT_USD_MAX: Decimal = Decimal::from_parts(103, 0, 0, false, 2);
/// How long the last accepted USDT/USD rate keeps converting. The rate moves by basis points a
/// day, so minutes; past it, a price that needs converting is dropped rather than passed through.
pub const USDT_USD_HOLD_SECS: u64 = 600;

impl QuoteUnit {
    /// Restates `price` from `from` into `to`. `usdt_usd` is USD per one USDT, and must have
    /// passed [`QuoteUnit::accepts_rate`]. `None` on arithmetic failure.
    pub fn convert(price: Decimal, from: Self, to: Self, usdt_usd: Decimal) -> Option<Decimal> {
        match (from, to) {
            (Self::Usd, Self::Usd) | (Self::Usdt, Self::Usdt) => Some(price),
            (Self::Usdt, Self::Usd) => price.checked_mul(usdt_usd),
            (Self::Usd, Self::Usdt) => price.checked_div(usdt_usd),
        }
    }

    /// Whether a USDT/USD rate is inside the accepted band.
    pub fn accepts_rate(usdt_usd: Decimal) -> bool {
        (USDT_USD_MIN..=USDT_USD_MAX).contains(&usdt_usd)
    }
}

define_simple_enum!(Side{ Bid = 0, Ask = 1});
impl Side {
    pub fn reverse(&self) -> Self {
        match self {
            Side::Bid => Side::Ask,
            Side::Ask => Side::Bid,
        }
    }
}

define_simple_enum! {
    #[derive(strum::EnumIter)]
    FeeTier {
        Tier0,
        Tier1,
        Tier2,
        Tier3,
        Tier4,
        Tier5,
        Tier6,
        Tier7,
        Tier8,
        Tier9
    }
}
#[allow(clippy::derivable_impls)]
impl Default for FeeTier {
    fn default() -> Self {
        Self::Tier0
    }
}
define_simple_enum!(TriggerPriceCondition{Mark = 0, Oracle = 1, LastTrade = 2});
define_simple_enum!(
    #[derive(strum::EnumIter)]
    TriggerDirection{ GreaterThanOrEqual = 0, LessThanOrEqual = 1}
);
define_simple_enum!(OrderType {
    Limit = 0,
    PostOnly = 1,
    FillOrKill = 2,
    ImmediateOrCancel = 3,
    PostOnlySlide = 4, // TODO: Delete this
    PostOnlyFront = 5, // TODO: Delete this
    // System-only ISO liquidation trigger, set by the reconcile path. Rejected for users and
    // never sent to the matching engine (executes via an internal IOC order).
    Liquidation = 6
});

define_simple_enum!(SpotCollateralTransferDirection {
    MarginToSpot = 0,
    SpotToMargin = 1
});
define_simple_enum!(AdminType {
    Protocol,
    Funding,
    Pricing,
    FeeTier,
    Credits,
    Referrals,
    MarketStatus,
    /// Holds the fees the exchange collects, and pays them on to the SDL or the treasury.
    Fees
});

define_simple_type!(
    #[cfg_attr(feature = "schema", derive(sov_universal_wallet::UniversalWallet))]
    TokenId(CustomString)
        + Debug
);
impl std::str::FromStr for TokenId {
    type Err = ();
    fn from_str(v: &str) -> Result<Self, Self::Err> {
        Ok(Self(CustomString::from(v)))
    }
}

// `Degen` can no longer be set; kept so ledgers stored before degen v2 still decode, as plain
// isolated ledgers.
define_simple_enum!(TradingMode{ Iso = 0, Cross = 1, Degen = 2 });

define_simple_enum!(DegenSettleReason {
    /// Loss reached the liquidation threshold: the whole margin goes to the vault.
    Liquidated = 0,
    /// Profit reached the win cap: margin plus cap paid out.
    Won = 1,
    /// Held past `DEGEN_TIMEOUT_RUNS`: settled at the run's oracle price.
    Timeout = 2,
    /// Queued close filled: settled at the run's oracle price.
    Closed = 3
});

define_simple_enum!(DegenUnfilledReason {
    /// Not filled within `DEGEN_ENTRY_EXPIRY_RUNS`.
    Expired = 0,
    /// `size * price` at the fill exceeded the maximum leverage on the margin.
    OverLeveraged = 1,
    /// The market's flow window had no room left for the margin.
    FlowCapped = 2,
    /// The market was switched to close-only while the open or vault deposit was queued.
    MarketClosed = 3
});

define_simple_enum!(DegenMarketStatus {
    /// Opens, closes, vault deposits and withdrawals all run.
    On = 0,
    /// No new open or vault deposit is accepted and the queued ones are returned; settlements,
    /// closes and vault withdrawals still run.
    CloseOnly = 1
});

define_simple_enum!(TradingCreditsUpdateType {
    /// Credit the user, funded from the USDC PNL pool.
    Add = 0,
    /// Debit the user, capped at their current credit balance.
    Remove = 1
});

define_enum! {
    /// Where a transfer endpoint holds value: a bucket within an account, or a protocol pool.
    ///
    /// Extensible: new buckets may be added with new discriminants without
    /// breaking existing on-chain encodings.
    #[derive(Copy)]
    #[non_exhaustive]
    #[strum_discriminants(non_exhaustive)]
    enum BalanceBucket {
        /// On-chain bank/wallet balance (outside the exchange).
        Bank = 0,
        /// Cross-margin balance.
        Cross = 1,
        /// Spot collateral balance.
        Spot = 2,
        /// Isolated-margin balance for a specific market.
        Iso(MarketId) = 3,
        /// The USDC borrow-lend pool. Protocol admin only: lends to `UsdcPnlPool`.
        UsdcBorrowLendPool = 4,
        /// The USDC PnL pool. Protocol admin only: repays `UsdcBorrowLendPool`.
        UsdcPnlPool = 5,
        /// The deprecated USDC insurance fund. Protocol admin only, as a source: its whole balance
        /// goes to `to_address`'s wallet, whatever the amount.
        UsdcInsuranceFund = 6,
        /// Credits held by a market's degen queue, outside the account's margin balances.
        DegenQueue(MarketId) = 7,
    }
}

define_simple_enum!(BorrowType {
    /// Internal borrows from trading operations (PnL, margin, etc.)
    Internal = 0,
    /// Synthetic borrow against an unrealized loss. No longer taken; kept so stored events
    /// still decode.
    UnrealizedLoss = 1,
    /// User-initiated borrows with actual fund withdrawal
    External = 2,
});

define_simple_enum!(RepayType {
    /// Borrow repayment from PnL processing
    PnlProcessing,
    /// Repayment of a synthetic unrealized-loss borrow. No longer emitted; kept so stored
    /// events still decode.
    Rebalance,
    /// Borrow repayment from balance updates in the form of a deposit
    BalanceUpdate,
});

define_simple_enum!(MarketTradingStatus {
    /// It can be actively traded.
    Active = 0,
    /// It cannot be traded, but can be pruned or force settled.
    /// Can go from Halted to Active, if the only action taken is pruning.
    Halted = 1,
    /// If force settling has started, the market enters Cleaning state.
    /// Nothing else can be done here.
    Cleaning = 2,
    /// Once the market is cleaned, it can become active again or it can be safely deleted.
    Cleaned = 3,
    /// Orders can only be posted into the orderbook and not executed, orders can still be cancelled.
    /// Can go from Active/Halted/Cleaned/CancelOnly/ReduceOnly to PostOnly. Can go from PostOnly to Halted/Active/CancelOnly/ReduceOnly.
    PostOnly = 4,
    /// Orders can only be cancelled.
    /// Can go from Active/Halted/Cleaned/PostOnly/ReduceOnly to CancelOnly. Can go from CancelOnly to Halted/Active/PostOnly/ReduceOnly.
    CancelOnly = 5,
    /// Perp markets only. Only cancels and new reduce-only orders. A perp market enters it when its
    /// mark price goes stale; an admin can also set it. It returns to Active automatically only on
    /// the mark price update that ends a period of staleness.
    ReduceOnly = 6,
});

define_enum!(
    enum TakeFromInsuranceFundReason {
        LiquidateBorrowLendLiability,
        LiquidateIsoPerpPosition(MarketId),
    }
);

define_enum!(
    enum PythLazerFeeds {
        None,
        Base(u32),
        Feeds { base: u32, quote: u32 },
    }
);

// Discount combinations are variants rather than a new account field, to avoid a state change.
define_simple_enum! {
    #[derive(strum::EnumIter)]
    MarginDiscount {
        None,
        LP,
        SuperLP,
        AssetWeightLP,
        AssetWeightSuperLP,
    }
}
#[allow(clippy::derivable_impls)]
impl Default for MarginDiscount {
    fn default() -> Self {
        Self::None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prices_convert_only_across_units_and_only_inside_the_band() {
        let rate = Decimal::new(998_452, 6);
        let price = Decimal::from(100);
        for unit in [QuoteUnit::Usd, QuoteUnit::Usdt] {
            assert_eq!(QuoteUnit::convert(price, unit, unit, rate), Some(price));
        }
        let usd = QuoteUnit::convert(price, QuoteUnit::Usdt, QuoteUnit::Usd, rate).unwrap();
        assert_eq!(usd, Decimal::new(998_452, 4));
        assert_eq!(
            QuoteUnit::convert(usd, QuoteUnit::Usd, QuoteUnit::Usdt, rate),
            Some(price)
        );
        assert_eq!(
            QuoteUnit::convert(price, QuoteUnit::Usd, QuoteUnit::Usdt, Decimal::ZERO),
            None
        );

        for (rate, accepted) in [
            (Decimal::ZERO, false),
            (Decimal::new(9_699, 4), false),
            (USDT_USD_MIN, true),
            (Decimal::ONE, true),
            (USDT_USD_MAX, true),
            (Decimal::new(10_301, 4), false),
        ] {
            assert_eq!(QuoteUnit::accepts_rate(rate), accepted, "{rate}");
        }
    }

    #[test]
    fn rwa_perps_are_priced_in_usd_and_crypto_perps_in_usdt() {
        assert_eq!(MarketId(1).kind().quote_unit(), Some(QuoteUnit::Usdt));
        assert_eq!(MarketId(10_000).kind().quote_unit(), None);
        for id in [20_000, 20_007, 21_000, 25_000, 28_000, 29_000] {
            assert_eq!(MarketId(id).kind().quote_unit(), Some(QuoteUnit::Usd));
        }
    }
}
