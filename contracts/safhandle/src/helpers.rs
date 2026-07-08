use cosmwasm_std::{MessageInfo, Uint128};

use crate::error::ContractError;

/// Enforce that exactly `expected` of `denom` was attached — no more, no less,
/// and no other coins. Overpayment and underpayment are both rejected.
pub fn assert_exact_fee(
    info: &MessageInfo,
    denom: &str,
    expected: Uint128,
) -> Result<(), ContractError> {
    if info.funds.len() != 1 {
        return Err(ContractError::InsufficientFee);
    }
    let coin = &info.funds[0];
    if coin.denom != denom || coin.amount != expected {
        return Err(ContractError::InsufficientFee);
    }
    Ok(())
}
