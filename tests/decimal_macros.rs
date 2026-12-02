//! The exported decimal macros must work from another crate with nothing but the macros in scope.

use bullet_exchange_interface::{fixed_pos_dec, pos_dec, surr_dec};

#[test]
fn exported_macros_need_no_imports() {
    assert_eq!(pos_dec!(1.25).to_string(), "1.25");
    assert_eq!(
        fixed_pos_dec!(0.1234567890129).to_string(),
        "0.123456789012"
    );
    assert_eq!(surr_dec!(-1.5).to_string(), "-1.5");
}
