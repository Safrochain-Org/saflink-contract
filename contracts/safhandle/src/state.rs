use cosmwasm_schema::cw_serde;
use cosmwasm_std::{Addr, Uint128};
use cw_storage_plus::{Item, Map};

/// Governance-updatable contract configuration. See `docs/STATE_SCHEMA.md`.
#[cw_serde]
pub struct Config {
    pub native_denom: String,
    pub name_registration_fee_usaf: Uint128,
    #[cfg(feature = "phone")]
    pub phone_link_fee_usaf: Uint128,
    pub dev_module_wallet: Addr,
    pub governance_admin: Addr,
    pub reserved_names: Vec<String>,
}

/// A registered short name, keyed by its normalized form (e.g. `john.saf`).
#[cw_serde]
pub struct NameRecord {
    pub owner: Addr,
    pub registered_at_height: u64,
    pub registered_at_time: u64,
}

/// A linked phone number, keyed by its bare digits (e.g. `243899123456`, no `+`).
#[cfg(feature = "phone")]
#[cw_serde]
pub struct PhoneRecord {
    pub owner: Addr,
    pub verified: bool,
    pub registered_at_height: u64,
    pub registered_at_time: u64,
    pub verified_at_time: Option<u64>,
}

pub const CONFIG: Item<Config> = Item::new("config");

/// Normalized name -> record.
pub const NAMES: Map<&str, NameRecord> = Map::new("names");
/// Phone digits -> record.
#[cfg(feature = "phone")]
pub const PHONES: Map<&str, PhoneRecord> = Map::new("phones");

/// Reverse index enforcing "one name per address".
pub const OWNER_NAMES: Map<&str, String> = Map::new("owner_names");
/// Reverse index enforcing "one phone per address".
#[cfg(feature = "phone")]
pub const OWNER_PHONES: Map<&str, String> = Map::new("owner_phones");

/// Addresses authorized to call `mark_phone_verified` (Phase 2).
#[cfg(feature = "phone")]
pub const VERIFIERS: Map<&str, bool> = Map::new("verifiers");
