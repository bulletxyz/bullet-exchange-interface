use std::cmp::Ordering;
use std::hash::{Hash, Hasher};
use std::str::FromStr;

use borsh::{BorshDeserialize, BorshSerialize};
use rust_decimal::Decimal;
use schemars;

use super::TryDecimalOps;
use crate::error::ConfigError;

#[derive(BorshDeserialize, BorshSerialize, Clone, Copy, Default)]
#[cfg_attr(feature = "schema", derive(sov_universal_wallet::UniversalWallet))]
pub struct SurrogateDecimal {
    flags: u32,
    hi: u32,
    lo: u32,
    mid: u32,
}

impl PartialEq for SurrogateDecimal {
    fn eq(&self, other: &Self) -> bool {
        Decimal::from(*self) == Decimal::from(*other)
    }
}

impl Eq for SurrogateDecimal {}

impl PartialOrd for SurrogateDecimal {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for SurrogateDecimal {
    fn cmp(&self, other: &Self) -> Ordering {
        Decimal::from(*self).cmp(&Decimal::from(*other))
    }
}

impl Hash for SurrogateDecimal {
    fn hash<H: Hasher>(&self, state: &mut H) {
        Decimal::from(*self).hash(state);
    }
}

impl std::fmt::Debug for SurrogateDecimal {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "SurrogateDecimal({})", Decimal::from(*self))
    }
}

impl std::fmt::Display for SurrogateDecimal {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", Decimal::from(*self))
    }
}

// Implement Serialize and Deserialize for SurrogateDecimal to mirror Decimal's behavior
impl serde::Serialize for SurrogateDecimal {
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serde::Serialize::serialize(&Decimal::from(*self), serializer)
    }
}

impl<'de> serde::Deserialize<'de> for SurrogateDecimal {
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let decimal: Decimal = serde::Deserialize::deserialize(deserializer)?;
        Ok(Self::from(decimal))
    }
}

impl From<SurrogateDecimal> for Decimal {
    fn from(surrogate: SurrogateDecimal) -> Decimal {
        // Use Decimal's internal constructor if available, or
        unsafe { std::mem::transmute::<SurrogateDecimal, Decimal>(surrogate) }
    }
}

impl From<Decimal> for SurrogateDecimal {
    fn from(decimal: Decimal) -> Self {
        unsafe { std::mem::transmute::<Decimal, Self>(decimal) }
    }
}

impl FromStr for SurrogateDecimal {
    type Err = ConfigError;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        Decimal::try_from_str(s).map(|x| x.into())
    }
}

impl schemars::JsonSchema for SurrogateDecimal {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "Decimal".into()
    }

    fn json_schema(generator: &mut schemars::SchemaGenerator) -> schemars::Schema {
        Decimal::json_schema(generator)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;

    fn surr(mantissa: i64, scale: u32) -> SurrogateDecimal {
        Decimal::new(mantissa, scale).into()
    }

    fn negative_zero() -> SurrogateDecimal {
        let mut zero = Decimal::ZERO;
        zero.set_sign_negative(true);
        zero.into()
    }

    #[test]
    fn compares_and_hashes_by_value() {
        let cases = [
            ("1.0 vs 1.00", surr(10, 1), surr(100, 2), Ordering::Equal),
            ("-0.1 vs -0.10", surr(-1, 1), surr(-10, 2), Ordering::Equal),
            ("-0 vs 0", negative_zero(), surr(0, 0), Ordering::Equal),
            ("-2 vs -1.5", surr(-2, 0), surr(-15, 1), Ordering::Less),
            ("-1 vs 0", surr(-1, 0), surr(0, 0), Ordering::Less),
            ("0 vs 0.001", surr(0, 0), surr(1, 3), Ordering::Less),
            ("2 vs 10.0", surr(2, 0), surr(100, 1), Ordering::Less),
        ];
        for (name, a, b, expected) in cases {
            assert_eq!(a.cmp(&b), expected, "{name}");
            assert_eq!(b.cmp(&a), expected.reverse(), "{name} reversed");
            if expected == Ordering::Equal {
                let map = HashMap::from([(a, name)]);
                assert_eq!(map.get(&b), Some(&name), "{name} hash lookup");
            }
        }
    }
}
