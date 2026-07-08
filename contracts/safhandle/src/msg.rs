use cosmwasm_schema::{cw_serde, QueryResponses};
use cosmwasm_std::Uint128;

// Referenced by the `#[returns(...)]` schema impl, which is not emitted for
// the wasm target — hence unused there.
#[allow(unused_imports)]
use crate::state::{Config, NameRecord};
#[cfg(feature = "phone")]
#[allow(unused_imports)]
use crate::state::PhoneRecord;

#[cw_serde]
pub struct InstantiateMsg {
    pub native_denom: String,
    pub name_registration_fee_usaf: Uint128,
    #[cfg(feature = "phone")]
    pub phone_link_fee_usaf: Uint128,
    pub dev_module_wallet: String,
    pub governance_admin: String,
}

#[cw_serde]
pub enum ExecuteMsg {
    /// Register a short name for the sender. Funds: exactly the name fee.
    RegisterName { name: String },
    /// Link a phone (bare digits, no `+`) to the sender. Funds: exactly the phone fee.
    #[cfg(feature = "phone")]
    LinkPhone { phone: String },
    /// Transfer name ownership. Owner-only.
    TransferName { name: String, new_owner: String },
    /// Release a name back to the pool. Owner-only.
    ReleaseName { name: String },
    /// Remove a phone link. Owner-only.
    #[cfg(feature = "phone")]
    ReleasePhone { phone: String },
    /// Governance-only partial config update.
    UpdateConfig {
        name_registration_fee_usaf: Option<Uint128>,
        #[cfg(feature = "phone")]
        phone_link_fee_usaf: Option<Uint128>,
        dev_module_wallet: Option<String>,
    },
    /// Phase 2: mark a phone verified. Verifier/governance only.
    #[cfg(feature = "phone")]
    MarkPhoneVerified { phone: String },
}

#[cw_serde]
#[derive(QueryResponses)]
pub enum QueryMsg {
    /// Resolve an input to an address. With the `phone` feature enabled, an
    /// all-digit input is auto-detected and resolved against the phone registry.
    #[returns(GetAddressResponse)]
    GetAddress { input: String },
    #[returns(AddressResponse)]
    ResolveName { name: String },
    #[cfg(feature = "phone")]
    #[returns(AddressResponse)]
    ResolvePhone { phone: String },
    #[returns(Config)]
    Config {},
    #[returns(NameRecord)]
    NameRecord { name: String },
    #[cfg(feature = "phone")]
    #[returns(PhoneRecord)]
    PhoneRecord { phone: String },
    /// Reverse lookup: the name (and phone, when enabled) owned by an address.
    #[returns(HandlesResponse)]
    Handles { address: String },
}

#[cw_serde]
pub struct GetAddressResponse {
    pub address: String,
    pub record_type: String,
    pub normalized_key: String,
    /// Phone verification status; only present when phone linking is enabled.
    #[cfg(feature = "phone")]
    pub verified: Option<bool>,
}

#[cw_serde]
pub struct AddressResponse {
    pub address: String,
}

/// Reverse-lookup result. Each field is `None` when the address owns no record
/// of that kind. See `docs/CONTRACT_API.md`.
#[cw_serde]
pub struct HandlesResponse {
    pub name: Option<String>,
    #[cfg(feature = "phone")]
    pub phone: Option<String>,
}

#[cw_serde]
pub struct MigrateMsg {
    /// Additive-only: extend the reserved name list on upgrade.
    pub add_reserved_names: Option<Vec<String>>,
}
