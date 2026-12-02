// `dec!` expands to `::rust_decimal::…`, so callers still need `rust_decimal` as a dependency.
#[doc(hidden)]
pub use rust_decimal::dec;

#[macro_export]
macro_rules! pos_dec {
    ($($args:tt)+) => {{
        let decimal = $crate::decimals::macros::dec!($($args)+);
        $crate::decimals::PositiveDecimal::new(decimal).expect("Invalid positive decimal literal")
    }};
}

#[macro_export]
macro_rules! fixed_pos_dec {
    ($($args:tt)+) => {{
        let decimal = $crate::pos_dec!($($args)+);
        $crate::decimals::FixedPositiveDecimal::new(decimal, $crate::decimals::RoundingMode::Down)
    }};
}

#[macro_export]
macro_rules! surr_dec {
    ($($args:tt)+) => {{
        let decimal = $crate::decimals::macros::dec!($($args)+);
        $crate::decimals::SurrogateDecimal::from(decimal)
    }};
}
