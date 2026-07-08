use cosmwasm_std::{coin, testing::MockApi, Addr, Empty, Uint128};
use cw_multi_test::{App, AppBuilder, Contract, ContractWrapper, Executor};

use safhandle::contract::{execute, instantiate, query};
use safhandle::msg::{
    AddressResponse, ExecuteMsg, GetAddressResponse, HandlesResponse, InstantiateMsg, QueryMsg,
};
use safhandle::state::Config;
use safhandle::ContractError;

const DENOM: &str = "usaf";
const NAME_FEE: u128 = 50_000_000;
#[cfg(feature = "phone")]
const PHONE_FEE: u128 = 100_000_000;
const PREFIX: &str = "addr_safro";

fn contract_code() -> Box<dyn Contract<Empty>> {
    Box::new(ContractWrapper::new(execute, instantiate, query))
}

struct Ctx {
    app: App,
    gov: Addr,
    dev: Addr,
    contract: Addr,
}

impl Ctx {
    fn addr(&self, name: &str) -> Addr {
        self.app.api().addr_make(name)
    }
}

fn setup() -> Ctx {
    let mut app = AppBuilder::new()
        .with_api(MockApi::default().with_prefix(PREFIX))
        .build(|router, api, storage| {
            for name in ["alice", "bob", "carol"] {
                let addr = api.addr_make(name);
                router
                    .bank
                    .init_balance(storage, &addr, vec![coin(1_000_000_000, DENOM)])
                    .unwrap();
            }
        });

    let gov = app.api().addr_make("gov");
    let dev = app.api().addr_make("dev");
    let code_id = app.store_code(contract_code());

    let contract = app
        .instantiate_contract(
            code_id,
            gov.clone(),
            &InstantiateMsg {
                native_denom: DENOM.to_string(),
                name_registration_fee_usaf: Uint128::new(NAME_FEE),
                #[cfg(feature = "phone")]
                phone_link_fee_usaf: Uint128::new(PHONE_FEE),
                dev_module_wallet: dev.to_string(),
                governance_admin: gov.to_string(),
            },
            &[],
            "safhandle",
            Some(gov.to_string()),
        )
        .unwrap();

    Ctx { app, gov, dev, contract }
}

fn register(ctx: &mut Ctx, who: &Addr, name: &str, amount: u128) -> anyhow::Result<()> {
    ctx.app
        .execute_contract(
            who.clone(),
            ctx.contract.clone(),
            &ExecuteMsg::RegisterName { name: name.to_string() },
            &[coin(amount, DENOM)],
        )
        .map(|_| ())
}

fn expect_err(res: anyhow::Result<()>, expected: ContractError) {
    let err = res.unwrap_err();
    assert_eq!(err.downcast::<ContractError>().unwrap(), expected);
}

#[test]
fn register_resolve_and_route_fee() {
    let mut ctx = setup();
    let alice = ctx.addr("alice");

    register(&mut ctx, &alice, "John", NAME_FEE).unwrap();

    let res: GetAddressResponse = ctx
        .app
        .wrap()
        .query_wasm_smart(&ctx.contract, &QueryMsg::GetAddress { input: "john".to_string() })
        .unwrap();
    assert_eq!(res.address, alice.to_string());
    assert_eq!(res.normalized_key, "john.saf");
    assert_eq!(res.record_type, "name");
    #[cfg(feature = "phone")]
    assert_eq!(res.verified, None);

    // The exact fee lands in the dev module wallet.
    let bal = ctx.app.wrap().query_balance(&ctx.dev, DENOM).unwrap();
    assert_eq!(bal.amount, Uint128::new(NAME_FEE));
}

#[test]
fn wrong_fee_is_rejected() {
    let mut ctx = setup();
    let alice = ctx.addr("alice");

    expect_err(
        register(&mut ctx, &alice, "john", NAME_FEE - 1),
        ContractError::InsufficientFee,
    );
    expect_err(
        register(&mut ctx, &alice, "john", NAME_FEE + 1),
        ContractError::InsufficientFee,
    );
}

#[test]
fn duplicate_name_is_rejected() {
    let mut ctx = setup();
    let alice = ctx.addr("alice");
    let bob = ctx.addr("bob");

    register(&mut ctx, &alice, "john", NAME_FEE).unwrap();
    expect_err(register(&mut ctx, &bob, "john", NAME_FEE), ContractError::NameTaken);
}

#[test]
fn one_name_per_address() {
    let mut ctx = setup();
    let alice = ctx.addr("alice");

    register(&mut ctx, &alice, "john", NAME_FEE).unwrap();
    expect_err(
        register(&mut ctx, &alice, "mary", NAME_FEE),
        ContractError::AlreadyOwnsName,
    );
}

#[test]
fn reserved_name_is_rejected() {
    let mut ctx = setup();
    let alice = ctx.addr("alice");
    expect_err(register(&mut ctx, &alice, "safro", NAME_FEE), ContractError::ReservedName);
}

#[test]
fn transfer_moves_ownership() {
    let mut ctx = setup();
    let alice = ctx.addr("alice");
    let bob = ctx.addr("bob");

    register(&mut ctx, &alice, "john", NAME_FEE).unwrap();
    ctx.app
        .execute_contract(
            alice.clone(),
            ctx.contract.clone(),
            &ExecuteMsg::TransferName {
                name: "john".to_string(),
                new_owner: bob.to_string(),
            },
            &[],
        )
        .unwrap();

    let res: AddressResponse = ctx
        .app
        .wrap()
        .query_wasm_smart(&ctx.contract, &QueryMsg::ResolveName { name: "john.saf".to_string() })
        .unwrap();
    assert_eq!(res.address, bob.to_string());

    // Alice no longer owns a name, so she can register a fresh one.
    register(&mut ctx, &alice, "alice", NAME_FEE).unwrap();
}

#[test]
fn release_then_reregister() {
    let mut ctx = setup();
    let alice = ctx.addr("alice");
    let bob = ctx.addr("bob");

    register(&mut ctx, &alice, "john", NAME_FEE).unwrap();
    ctx.app
        .execute_contract(
            alice.clone(),
            ctx.contract.clone(),
            &ExecuteMsg::ReleaseName { name: "john".to_string() },
            &[],
        )
        .unwrap();

    // No grace period in Phase 1: immediately re-registrable by anyone.
    register(&mut ctx, &bob, "john", NAME_FEE).unwrap();
}

/// Emails and other special-character input are rejected at registration.
/// An `@` yields the dedicated `EmailNotAllowed` error; everything else that
/// breaks the charset yields `InvalidName`.
#[test]
fn rejects_email_and_special_input() {
    let mut ctx = setup();
    let alice = ctx.addr("alice");

    expect_err(
        register(&mut ctx, &alice, "john@gmail.com", NAME_FEE),
        ContractError::EmailNotAllowed,
    );
    expect_err(
        register(&mut ctx, &alice, "john.com", NAME_FEE),
        ContractError::InvalidName,
    );
    expect_err(
        register(&mut ctx, &alice, "café", NAME_FEE),
        ContractError::InvalidName,
    );
    expect_err(
        register(&mut ctx, &alice, "under_score", NAME_FEE),
        ContractError::InvalidName,
    );
    // Uppercase is accepted but normalized to lowercase.
    register(&mut ctx, &alice, "MixedCase", NAME_FEE).unwrap();
    let res: AddressResponse = ctx
        .app
        .wrap()
        .query_wasm_smart(
            &ctx.contract,
            &QueryMsg::ResolveName { name: "mixedcase".to_string() },
        )
        .unwrap();
    assert_eq!(res.address, alice.to_string());
}

#[test]
fn handles_reverse_lookup_name_only() {
    let mut ctx = setup();
    let alice = ctx.addr("alice");
    let bob = ctx.addr("bob");

    register(&mut ctx, &alice, "john", NAME_FEE).unwrap();

    let res: HandlesResponse = ctx
        .app
        .wrap()
        .query_wasm_smart(&ctx.contract, &QueryMsg::Handles { address: alice.to_string() })
        .unwrap();
    assert_eq!(res.name, Some("john.saf".to_string()));

    // An address with no records gets None.
    let res: HandlesResponse = ctx
        .app
        .wrap()
        .query_wasm_smart(&ctx.contract, &QueryMsg::Handles { address: bob.to_string() })
        .unwrap();
    assert_eq!(res.name, None);

    // After releasing the name, the reverse index clears.
    ctx.app
        .execute_contract(
            alice.clone(),
            ctx.contract.clone(),
            &ExecuteMsg::ReleaseName { name: "john".to_string() },
            &[],
        )
        .unwrap();
    let res: HandlesResponse = ctx
        .app
        .wrap()
        .query_wasm_smart(&ctx.contract, &QueryMsg::Handles { address: alice.to_string() })
        .unwrap();
    assert_eq!(res.name, None);
}

#[cfg(feature = "phone")]
#[test]
fn link_and_resolve_phone() {
    let mut ctx = setup();
    let alice = ctx.addr("alice");

    ctx.app
        .execute_contract(
            alice.clone(),
            ctx.contract.clone(),
            &ExecuteMsg::LinkPhone { phone: "243899123456".to_string() },
            &[coin(PHONE_FEE, DENOM)],
        )
        .unwrap();

    let res: GetAddressResponse = ctx
        .app
        .wrap()
        .query_wasm_smart(
            &ctx.contract,
            &QueryMsg::GetAddress { input: "243899123456".to_string() },
        )
        .unwrap();
    assert_eq!(res.address, alice.to_string());
    assert_eq!(res.record_type, "phone");
    assert_eq!(res.verified, Some(false));
}

#[cfg(feature = "phone")]
#[test]
fn handles_reverse_lookup() {
    let mut ctx = setup();
    let alice = ctx.addr("alice");
    let bob = ctx.addr("bob");

    // Alice registers a name and links a phone.
    register(&mut ctx, &alice, "john", NAME_FEE).unwrap();
    ctx.app
        .execute_contract(
            alice.clone(),
            ctx.contract.clone(),
            &ExecuteMsg::LinkPhone { phone: "243899123456".to_string() },
            &[coin(PHONE_FEE, DENOM)],
        )
        .unwrap();

    // Reverse lookup returns both handles for Alice.
    let res: HandlesResponse = ctx
        .app
        .wrap()
        .query_wasm_smart(&ctx.contract, &QueryMsg::Handles { address: alice.to_string() })
        .unwrap();
    assert_eq!(res.name, Some("john.saf".to_string()));
    assert_eq!(res.phone, Some("243899123456".to_string()));

    // An address with no records gets None on both.
    let res: HandlesResponse = ctx
        .app
        .wrap()
        .query_wasm_smart(&ctx.contract, &QueryMsg::Handles { address: bob.to_string() })
        .unwrap();
    assert_eq!(res.name, None);
    assert_eq!(res.phone, None);

    // After releasing the name, the reverse index clears.
    ctx.app
        .execute_contract(
            alice.clone(),
            ctx.contract.clone(),
            &ExecuteMsg::ReleaseName { name: "john".to_string() },
            &[],
        )
        .unwrap();
    let res: HandlesResponse = ctx
        .app
        .wrap()
        .query_wasm_smart(&ctx.contract, &QueryMsg::Handles { address: alice.to_string() })
        .unwrap();
    assert_eq!(res.name, None);
    assert_eq!(res.phone, Some("243899123456".to_string()));
}

#[test]
fn update_config_is_governance_only() {
    let mut ctx = setup();
    let alice = ctx.addr("alice");
    let gov = ctx.gov.clone();

    let unauthorized = ctx
        .app
        .execute_contract(
            alice,
            ctx.contract.clone(),
            &ExecuteMsg::UpdateConfig {
                name_registration_fee_usaf: Some(Uint128::new(75_000_000)),
                #[cfg(feature = "phone")]
                phone_link_fee_usaf: None,
                dev_module_wallet: None,
            },
            &[],
        )
        .map(|_| ());
    expect_err(unauthorized, ContractError::Unauthorized);

    ctx.app
        .execute_contract(
            gov,
            ctx.contract.clone(),
            &ExecuteMsg::UpdateConfig {
                name_registration_fee_usaf: Some(Uint128::new(75_000_000)),
                #[cfg(feature = "phone")]
                phone_link_fee_usaf: None,
                dev_module_wallet: None,
            },
            &[],
        )
        .unwrap();

    let config: Config = ctx
        .app
        .wrap()
        .query_wasm_smart(&ctx.contract, &QueryMsg::Config {})
        .unwrap();
    assert_eq!(config.name_registration_fee_usaf, Uint128::new(75_000_000));
}
