#!/usr/bin/env bash
#
# Deploys the safhandle contract to the Safrochain testnet:
#   1. store   artifacts/safhandle.wasm  -> new code_id
#   2. instantiate from that code_id     -> new address (Config initialized)
#   3. prints the address to record in .env and config/testnet.json
#
# Usage (from safhandle-contract/):
#   bash scripts/deploy-testnet.sh
#
# Prerequisites: safrochaind in PATH, key `issoni` imported and funded.
set -euo pipefail

# ─────────────── Settings (edit if needed) ───────────────
KEY="issoni"                                                     # signer (funded, = governance_admin)
ADMIN_ADDR="addr_safro1qyzdpg5v9xepwn0jx65uxhjrq07t8v8w93qq7d"   # contract admin (allows future migrations)
GOV_ADMIN="$ADMIN_ADDR"                                          # governance_admin in Config
DEV_WALLET="$ADMIN_ADDR"                                         # dev_module_wallet (receives fees) — TODO: dedicated wallet?
LABEL="safhandle-registry-v1"
NODE="https://rpc.testnet.safrochain.com:443"
CHAIN_ID="safro-testnet-1"
GAS_PRICES="0.025usaf"
GAS_ADJ="1.4"
WASM="artifacts/safhandle.wasm"
CONFIG_JSON="config/testnet.json"
# Keyring backend: leave empty for the client default (the one that lists your keys).
# Set "test" or "file" if your keys live there, e.g. KEYRING="--keyring-backend test"
KEYRING=""
# ─────────────────────────────────────────────────────────────

BIN="safrochaind"
TXFLAGS="--from $KEY --node $NODE --chain-id $CHAIN_ID --gas auto --gas-adjustment $GAS_ADJ --gas-prices $GAS_PRICES --broadcast-mode sync -y --output json $KEYRING"

cd "$(dirname "$0")/.."   # -> safhandle-contract/ root

[ -f "$WASM" ] || { echo "❌ $WASM not found. Build the contract first." >&2; exit 1; }

# Reads a value from config/testnet.json (dotted path, e.g. safhandle.nameRegistrationFeeUsaf)
cfg() { python3 -c "import json,functools; d=json.load(open('$CONFIG_JSON')); print(functools.reduce(lambda a,k:a[k],'$1'.split('.'),d))"; }

DENOM="$(cfg coinMinimalDenom)"
NAME_FEE="$(cfg safhandle.nameRegistrationFeeUsaf)"
# Phone linking is a Phase 2 feature, compiled out of the v1 wasm. The v1
# InstantiateMsg has no phone_link_fee_usaf field; passing it would be rejected
# (cw_serde denies unknown fields). Re-add PHONE_FEE below when deploying a
# wasm built with `--features phone`.
# PHONE_FEE="$(cfg safhandle.phoneLinkFeeUsaf)"

# Extracts an event attribute from the `query tx` JSON output (handles legacy base64).
# NB: the program is passed via `-c` (not a heredoc), otherwise the heredoc would occupy
# stdin and json.load(sys.stdin) would read empty instead of the JSON sent by the pipe.
attr() { # $1 = event.type  $2 = attribute.key   (reads JSON on stdin)
  python3 -c '
import sys, json, base64
etype, ekey = sys.argv[1], sys.argv[2]
d = json.load(sys.stdin)
def dec(s):
    if s is None: return None
    try:  return base64.b64decode(s).decode()   # SDK legacy: base64 attrs
    except Exception: return s
for ev in d.get("events", []):
    if ev.get("type") == etype:
        for a in ev.get("attributes", []):
            k = a.get("key"); v = a.get("value")
            if k == ekey or dec(k) == ekey:
                print(v if k == ekey else dec(v)); sys.exit(0)
sys.exit(f"{etype}.{ekey} not found in events")
' "$1" "$2"
}

# Waits for a tx to be included, then returns its full JSON on stdout.
# Tolerates the delay before the tx is indexed (query tx then returns
# empty or an error). Fails cleanly if the tx is included with code != 0.
wait_tx() { # $1 = txhash
  local hash="$1" i out rc
  for i in $(seq 1 40); do
    sleep 2
    out=$($BIN query tx "$hash" --node "$NODE" --output json 2>/dev/null) || true
    [ -z "$out" ] && continue
    # python exit code: 0 = included OK, 2 = included but failed, 3 = not valid JSON yet
    if printf '%s' "$out" | python3 -c "
import sys,json
try: d=json.load(sys.stdin)
except Exception: sys.exit(3)
sys.exit(0 if d.get('code',0) in (0,None) else 2)"; then
      printf '%s' "$out"; return 0
    else
      rc=$?
      if [ "$rc" = "2" ]; then
        echo "❌ tx $hash included but failed:" >&2
        printf '%s' "$out" | python3 -c "import sys,json;print(json.load(sys.stdin).get('raw_log','')[:400])" >&2
        exit 1
      fi
      # rc=3 -> not indexed yet, retry
    fi
  done
  echo "❌ tx $hash not found after ~80s." >&2; exit 1
}

# Optional: pass an already-stored code_id as the 1st argument to skip the `store`
# (useful to re-instantiate without re-uploading the wasm and paying gas again).
if [ -n "${1:-}" ]; then
  CODE_ID="$1"
  echo "▶ store skipped — reusing code_id $CODE_ID"
else
  echo "▶ store $WASM (signer: $KEY)…"
  STORE_HASH=$($BIN tx wasm store "$WASM" $TXFLAGS | python3 -c "import sys,json;print(json.load(sys.stdin)['txhash'])")
  echo "  txhash: $STORE_HASH — waiting for inclusion…"
  CODE_ID=$(wait_tx "$STORE_HASH" | attr store_code code_id)
  echo "✅ code_id = $CODE_ID"
fi

INIT_MSG=$(python3 -c "
import json
print(json.dumps({
  'native_denom': '$DENOM',
  'name_registration_fee_usaf': '$NAME_FEE',
  'dev_module_wallet': '$DEV_WALLET',
  'governance_admin': '$GOV_ADMIN',
}))")
echo "▶ instantiate code_id $CODE_ID"
echo "  msg: $INIT_MSG"
INIT_HASH=$($BIN tx wasm instantiate "$CODE_ID" "$INIT_MSG" \
  --label "$LABEL" --admin "$ADMIN_ADDR" $TXFLAGS \
  | python3 -c "import sys,json;print(json.load(sys.stdin)['txhash'])")
echo "  txhash: $INIT_HASH — waiting for inclusion…"
CONTRACT_ADDR=$(wait_tx "$INIT_HASH" | attr instantiate _contract_address)

echo ""
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo "✅ safhandle contract deployed!"
echo "   code_id: $CODE_ID"
echo "   address: $CONTRACT_ADDR"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo ""
echo "Quick check:"
echo "  $BIN query wasm contract-state smart $CONTRACT_ADDR '{\"config\":{}}' --node $NODE --output json"
