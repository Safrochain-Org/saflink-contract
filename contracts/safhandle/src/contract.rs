#[cfg(not(feature = "library"))]
use cosmwasm_std::entry_point;
use cosmwasm_std::{
    to_json_binary, BankMsg, Binary, Coin, Deps, DepsMut, Env, MessageInfo, Response, StdError,
    StdResult, Uint128,
};
#[cfg(feature = "phone")]
use cosmwasm_std::Order;
use cw2::set_contract_version;

use crate::error::ContractError;
use crate::helpers::assert_exact_fee;
use crate::msg::{
    AddressResponse, ExecuteMsg, GetAddressResponse, HandlesResponse, InstantiateMsg, MigrateMsg,
    QueryMsg,
};
use crate::state::{Config, NameRecord, CONFIG, NAMES, OWNER_NAMES};
#[cfg(feature = "phone")]
use crate::state::{PhoneRecord, OWNER_PHONES, PHONES, VERIFIERS};
use crate::validation::{label_of, normalize_name, DEFAULT_RESERVED};
#[cfg(feature = "phone")]
use crate::validation::{looks_like_phone, validate_phone};

const CONTRACT_NAME: &str = "safrochain:safhandle";
const CONTRACT_VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg_attr(not(feature = "library"), entry_point)]
pub fn instantiate(
    deps: DepsMut,
    _env: Env,
    _info: MessageInfo,
    msg: InstantiateMsg,
) -> Result<Response, ContractError> {
    set_contract_version(deps.storage, CONTRACT_NAME, CONTRACT_VERSION)?;

    let config = Config {
        native_denom: msg.native_denom,
        name_registration_fee_usaf: msg.name_registration_fee_usaf,
        #[cfg(feature = "phone")]
        phone_link_fee_usaf: msg.phone_link_fee_usaf,
        dev_module_wallet: deps.api.addr_validate(&msg.dev_module_wallet)?,
        governance_admin: deps.api.addr_validate(&msg.governance_admin)?,
        reserved_names: DEFAULT_RESERVED.iter().map(|s| s.to_string()).collect(),
    };
    CONFIG.save(deps.storage, &config)?;

    Ok(Response::new()
        .add_attribute("action", "instantiate")
        .add_attribute("governance_admin", config.governance_admin)
        .add_attribute("dev_module_wallet", config.dev_module_wallet))
}

#[cfg_attr(not(feature = "library"), entry_point)]
pub fn execute(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    msg: ExecuteMsg,
) -> Result<Response, ContractError> {
    match msg {
        ExecuteMsg::RegisterName { name } => execute_register_name(deps, env, info, name),
        #[cfg(feature = "phone")]
        ExecuteMsg::LinkPhone { phone } => execute_link_phone(deps, env, info, phone),
        ExecuteMsg::TransferName { name, new_owner } => {
            execute_transfer_name(deps, info, name, new_owner)
        }
        ExecuteMsg::ReleaseName { name } => execute_release_name(deps, info, name),
        #[cfg(feature = "phone")]
        ExecuteMsg::ReleasePhone { phone } => execute_release_phone(deps, info, phone),
        #[cfg(feature = "phone")]
        ExecuteMsg::UpdateConfig {
            name_registration_fee_usaf,
            phone_link_fee_usaf,
            dev_module_wallet,
        } => execute_update_config(
            deps,
            info,
            name_registration_fee_usaf,
            phone_link_fee_usaf,
            dev_module_wallet,
        ),
        #[cfg(not(feature = "phone"))]
        ExecuteMsg::UpdateConfig {
            name_registration_fee_usaf,
            dev_module_wallet,
        } => execute_update_config(deps, info, name_registration_fee_usaf, dev_module_wallet),
        #[cfg(feature = "phone")]
        ExecuteMsg::MarkPhoneVerified { phone } => {
            execute_mark_phone_verified(deps, env, info, phone)
        }
    }
}

fn execute_register_name(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    name: String,
) -> Result<Response, ContractError> {
    let config = CONFIG.load(deps.storage)?;
    let normalized = normalize_name(&name)?;

    if config
        .reserved_names
        .iter()
        .any(|r| r == label_of(&normalized))
    {
        return Err(ContractError::ReservedName);
    }
    if NAMES.has(deps.storage, normalized.as_str()) {
        return Err(ContractError::NameTaken);
    }
    if OWNER_NAMES.has(deps.storage, info.sender.as_str()) {
        return Err(ContractError::AlreadyOwnsName);
    }
    assert_exact_fee(&info, &config.native_denom, config.name_registration_fee_usaf)?;

    NAMES.save(
        deps.storage,
        normalized.as_str(),
        &NameRecord {
            owner: info.sender.clone(),
            registered_at_height: env.block.height,
            registered_at_time: env.block.time.seconds(),
        },
    )?;
    OWNER_NAMES.save(deps.storage, info.sender.as_str(), &normalized)?;

    Ok(Response::new()
        .add_message(fee_payout(&config, config.name_registration_fee_usaf))
        .add_attribute("action", "register_name")
        .add_attribute("name", normalized)
        .add_attribute("owner", info.sender)
        .add_attribute("fee_usaf", config.name_registration_fee_usaf.to_string()))
}

#[cfg(feature = "phone")]
fn execute_link_phone(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    phone: String,
) -> Result<Response, ContractError> {
    let config = CONFIG.load(deps.storage)?;
    let normalized = validate_phone(&phone)?;

    if PHONES.has(deps.storage, normalized.as_str()) {
        return Err(ContractError::PhoneTaken);
    }
    if OWNER_PHONES.has(deps.storage, info.sender.as_str()) {
        return Err(ContractError::AlreadyOwnsPhone);
    }
    assert_exact_fee(&info, &config.native_denom, config.phone_link_fee_usaf)?;

    PHONES.save(
        deps.storage,
        normalized.as_str(),
        &PhoneRecord {
            owner: info.sender.clone(),
            verified: false,
            registered_at_height: env.block.height,
            registered_at_time: env.block.time.seconds(),
            verified_at_time: None,
        },
    )?;
    OWNER_PHONES.save(deps.storage, info.sender.as_str(), &normalized)?;

    Ok(Response::new()
        .add_message(fee_payout(&config, config.phone_link_fee_usaf))
        .add_attribute("action", "link_phone")
        .add_attribute("phone", normalized)
        .add_attribute("owner", info.sender)
        .add_attribute("fee_usaf", config.phone_link_fee_usaf.to_string())
        .add_attribute("verified", "false"))
}

fn execute_transfer_name(
    deps: DepsMut,
    info: MessageInfo,
    name: String,
    new_owner: String,
) -> Result<Response, ContractError> {
    let normalized = normalize_name(&name)?;
    let mut record = NAMES
        .may_load(deps.storage, normalized.as_str())?
        .ok_or(ContractError::NotFound)?;
    if record.owner != info.sender {
        return Err(ContractError::Unauthorized);
    }

    let new_owner = deps.api.addr_validate(&new_owner)?;
    // "One name per address": the recipient must not already hold a name.
    if OWNER_NAMES.has(deps.storage, new_owner.as_str()) {
        return Err(ContractError::AlreadyOwnsName);
    }

    record.owner = new_owner.clone();
    NAMES.save(deps.storage, normalized.as_str(), &record)?;
    OWNER_NAMES.remove(deps.storage, info.sender.as_str());
    OWNER_NAMES.save(deps.storage, new_owner.as_str(), &normalized)?;

    Ok(Response::new()
        .add_attribute("action", "transfer_name")
        .add_attribute("name", normalized)
        .add_attribute("from", info.sender)
        .add_attribute("to", new_owner))
}

fn execute_release_name(
    deps: DepsMut,
    info: MessageInfo,
    name: String,
) -> Result<Response, ContractError> {
    let normalized = normalize_name(&name)?;
    let record = NAMES
        .may_load(deps.storage, normalized.as_str())?
        .ok_or(ContractError::NotFound)?;
    if record.owner != info.sender {
        return Err(ContractError::Unauthorized);
    }

    NAMES.remove(deps.storage, normalized.as_str());
    OWNER_NAMES.remove(deps.storage, info.sender.as_str());

    Ok(Response::new()
        .add_attribute("action", "release_name")
        .add_attribute("name", normalized)
        .add_attribute("owner", info.sender))
}

#[cfg(feature = "phone")]
fn execute_release_phone(
    deps: DepsMut,
    info: MessageInfo,
    phone: String,
) -> Result<Response, ContractError> {
    let normalized = validate_phone(&phone)?;
    let record = PHONES
        .may_load(deps.storage, normalized.as_str())?
        .ok_or(ContractError::NotFound)?;
    if record.owner != info.sender {
        return Err(ContractError::Unauthorized);
    }

    PHONES.remove(deps.storage, normalized.as_str());
    OWNER_PHONES.remove(deps.storage, info.sender.as_str());

    Ok(Response::new()
        .add_attribute("action", "release_phone")
        .add_attribute("phone", normalized)
        .add_attribute("owner", info.sender))
}

#[cfg(feature = "phone")]
fn execute_update_config(
    deps: DepsMut,
    info: MessageInfo,
    name_fee: Option<Uint128>,
    phone_fee: Option<Uint128>,
    dev_wallet: Option<String>,
) -> Result<Response, ContractError> {
    let mut config = CONFIG.load(deps.storage)?;
    if info.sender != config.governance_admin {
        return Err(ContractError::Unauthorized);
    }

    if let Some(fee) = name_fee {
        config.name_registration_fee_usaf = fee;
    }
    if let Some(fee) = phone_fee {
        config.phone_link_fee_usaf = fee;
    }
    if let Some(wallet) = dev_wallet {
        config.dev_module_wallet = deps.api.addr_validate(&wallet)?;
    }
    CONFIG.save(deps.storage, &config)?;

    Ok(Response::new()
        .add_attribute("action", "update_config")
        .add_attribute("updated_by", info.sender))
}

#[cfg(not(feature = "phone"))]
fn execute_update_config(
    deps: DepsMut,
    info: MessageInfo,
    name_fee: Option<Uint128>,
    dev_wallet: Option<String>,
) -> Result<Response, ContractError> {
    let mut config = CONFIG.load(deps.storage)?;
    if info.sender != config.governance_admin {
        return Err(ContractError::Unauthorized);
    }

    if let Some(fee) = name_fee {
        config.name_registration_fee_usaf = fee;
    }
    if let Some(wallet) = dev_wallet {
        config.dev_module_wallet = deps.api.addr_validate(&wallet)?;
    }
    CONFIG.save(deps.storage, &config)?;

    Ok(Response::new()
        .add_attribute("action", "update_config")
        .add_attribute("updated_by", info.sender))
}

#[cfg(feature = "phone")]
fn execute_mark_phone_verified(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    phone: String,
) -> Result<Response, ContractError> {
    let config = CONFIG.load(deps.storage)?;
    let authorized = info.sender == config.governance_admin
        || VERIFIERS
            .may_load(deps.storage, info.sender.as_str())?
            .unwrap_or(false);
    if !authorized {
        return Err(ContractError::Unauthorized);
    }

    let normalized = validate_phone(&phone)?;
    let mut record = PHONES
        .may_load(deps.storage, normalized.as_str())?
        .ok_or(ContractError::NotFound)?;
    record.verified = true;
    record.verified_at_time = Some(env.block.time.seconds());
    PHONES.save(deps.storage, normalized.as_str(), &record)?;

    Ok(Response::new()
        .add_attribute("action", "mark_phone_verified")
        .add_attribute("phone", normalized)
        .add_attribute("verified", "true"))
}

fn fee_payout(config: &Config, amount: Uint128) -> BankMsg {
    BankMsg::Send {
        to_address: config.dev_module_wallet.to_string(),
        amount: vec![Coin {
            denom: config.native_denom.clone(),
            amount,
        }],
    }
}

#[cfg_attr(not(feature = "library"), entry_point)]
pub fn query(deps: Deps, _env: Env, msg: QueryMsg) -> StdResult<Binary> {
    match msg {
        QueryMsg::GetAddress { input } => to_json_binary(&query_get_address(deps, input)?),
        QueryMsg::ResolveName { name } => to_json_binary(&query_resolve_name(deps, name)?),
        #[cfg(feature = "phone")]
        QueryMsg::ResolvePhone { phone } => to_json_binary(&query_resolve_phone(deps, phone)?),
        QueryMsg::Config {} => to_json_binary(&CONFIG.load(deps.storage)?),
        QueryMsg::NameRecord { name } => to_json_binary(&query_name_record(deps, name)?),
        #[cfg(feature = "phone")]
        QueryMsg::PhoneRecord { phone } => to_json_binary(&query_phone_record(deps, phone)?),
        QueryMsg::Handles { address } => to_json_binary(&query_handles(deps, address)?),
    }
}

fn not_found() -> StdError {
    StdError::generic_err("Record not found")
}

fn to_std(err: ContractError) -> StdError {
    StdError::generic_err(err.to_string())
}

fn query_get_address(deps: Deps, input: String) -> StdResult<GetAddressResponse> {
    // An all-digit input resolves against the phone registry (Phase 2 only).
    #[cfg(feature = "phone")]
    if looks_like_phone(&input) {
        let phone = validate_phone(&input).map_err(to_std)?;
        let record = PHONES
            .may_load(deps.storage, phone.as_str())?
            .ok_or_else(not_found)?;
        return Ok(GetAddressResponse {
            address: record.owner.into_string(),
            record_type: "phone".to_string(),
            normalized_key: phone,
            verified: Some(record.verified),
        });
    }

    let normalized = normalize_name(&input).map_err(to_std)?;
    let record = NAMES
        .may_load(deps.storage, normalized.as_str())?
        .ok_or_else(not_found)?;
    Ok(GetAddressResponse {
        address: record.owner.into_string(),
        record_type: "name".to_string(),
        normalized_key: normalized,
        #[cfg(feature = "phone")]
        verified: None,
    })
}

fn query_resolve_name(deps: Deps, name: String) -> StdResult<AddressResponse> {
    let normalized = normalize_name(&name).map_err(to_std)?;
    let record = NAMES
        .may_load(deps.storage, normalized.as_str())?
        .ok_or_else(not_found)?;
    Ok(AddressResponse {
        address: record.owner.into_string(),
    })
}

#[cfg(feature = "phone")]
fn query_resolve_phone(deps: Deps, phone: String) -> StdResult<AddressResponse> {
    let normalized = validate_phone(&phone).map_err(to_std)?;
    let record = PHONES
        .may_load(deps.storage, normalized.as_str())?
        .ok_or_else(not_found)?;
    Ok(AddressResponse {
        address: record.owner.into_string(),
    })
}

fn query_name_record(deps: Deps, name: String) -> StdResult<NameRecord> {
    let normalized = normalize_name(&name).map_err(to_std)?;
    NAMES
        .may_load(deps.storage, normalized.as_str())?
        .ok_or_else(not_found)
}

#[cfg(feature = "phone")]
fn query_phone_record(deps: Deps, phone: String) -> StdResult<PhoneRecord> {
    let normalized = validate_phone(&phone).map_err(to_std)?;
    PHONES
        .may_load(deps.storage, normalized.as_str())?
        .ok_or_else(not_found)
}

/// Reverse lookup via the owner indexes — direct key reads, never a scan.
/// Returns `None` for whichever record the address does not hold.
fn query_handles(deps: Deps, address: String) -> StdResult<HandlesResponse> {
    let addr = deps.api.addr_validate(&address)?;
    Ok(HandlesResponse {
        name: OWNER_NAMES.may_load(deps.storage, addr.as_str())?,
        #[cfg(feature = "phone")]
        phone: OWNER_PHONES.may_load(deps.storage, addr.as_str())?,
    })
}

#[cfg_attr(not(feature = "library"), entry_point)]
pub fn migrate(deps: DepsMut, _env: Env, msg: MigrateMsg) -> Result<Response, ContractError> {
    // Re-key phone records from the legacy `+243…` form to bare digits `243…`
    // (see validation.rs). Idempotent: entries already bare are skipped, so a
    // second migrate run is a no-op. Compiled out unless the `phone` feature is on.
    #[cfg(feature = "phone")]
    let phones_rekeyed: u32 = {
        let phones: Vec<(String, PhoneRecord)> = PHONES
            .range(deps.storage, None, None, Order::Ascending)
            .collect::<StdResult<_>>()?;
        let mut rekeyed: u32 = 0;
        for (old_key, record) in phones {
            if let Some(stripped) = old_key.strip_prefix('+') {
                PHONES.remove(deps.storage, &old_key);
                PHONES.save(deps.storage, stripped, &record)?;
                rekeyed += 1;
            }
        }
        // The reverse index keeps the phone string as its *value*; strip that too.
        let owners: Vec<(String, String)> = OWNER_PHONES
            .range(deps.storage, None, None, Order::Ascending)
            .collect::<StdResult<_>>()?;
        for (owner, phone) in owners {
            if let Some(stripped) = phone.strip_prefix('+') {
                OWNER_PHONES.save(deps.storage, &owner, &stripped.to_string())?;
            }
        }
        rekeyed
    };

    if let Some(add) = msg.add_reserved_names {
        CONFIG.update(deps.storage, |mut config| -> Result<_, ContractError> {
            for name in add {
                if !config.reserved_names.contains(&name) {
                    config.reserved_names.push(name);
                }
            }
            Ok(config)
        })?;
    }
    set_contract_version(deps.storage, CONTRACT_NAME, CONTRACT_VERSION)?;

    let resp = Response::new().add_attribute("action", "migrate");
    #[cfg(feature = "phone")]
    let resp = resp.add_attribute("phones_rekeyed", phones_rekeyed.to_string());
    Ok(resp)
}
