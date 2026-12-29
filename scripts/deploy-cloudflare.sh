#!/usr/bin/env bash
set -euo pipefail

# Cloudflare Pages & DNS Deployment Script for skydrinking.cargoship.lol
# Security: CF_API_TOKEN is loaded strictly in-memory and never printed/logged.
# Preserves all existing cargoship.lol DNS records untouched.

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"
SRC_DIR="${REPO_ROOT}/dist"

NO_BUILD=0
if [[ "${1:-}" == "--no-build" ]]; then
  NO_BUILD=1
fi

ACCT="045403b340b605e33b6a494c8349e077"
ZONE_ID="1afe4cd3ff624a1bfe2f38c50599dff7"
PROJECT="skydrinking"
DOMAIN="skydrinking.cargoship.lol"
TARGET_HOST="${PROJECT}.pages.dev"
API_BASE="https://api.cloudflare.com/client/v4"

if [[ "$NO_BUILD" -eq 0 && -x "${REPO_ROOT}/scripts/build.sh" ]]; then
  echo "[build] Running scripts/build.sh..."
  "${REPO_ROOT}/scripts/build.sh"
fi

CF_API_TOKEN="$(tr -d '\r\n' < /home/andy/.config/cloudflare/api_token)"
if [[ -z "${CF_API_TOKEN}" ]]; then
  echo "ERROR: Failed to load Cloudflare API token." >&2
  exit 1
fi

cf_api() {
  local method="$1"
  local path="$2"
  local data="${3:-}"
  if [[ -n "$data" ]]; then
    curl -sS -X "$method" "${API_BASE}${path}" \
      -H "Authorization: Bearer ${CF_API_TOKEN}" \
      -H "Content-Type: application/json" \
      --data "$data"
  else
    curl -sS -X "$method" "${API_BASE}${path}" \
      -H "Authorization: Bearer ${CF_API_TOKEN}" \
      -H "Content-Type: application/json"
  fi
}

echo "[pages] Ensuring project '${PROJECT}' exists..."
if ! cf_api GET "/accounts/${ACCT}/pages/projects/${PROJECT}" | jq -e '.success == true' >/dev/null 2>&1; then
  create_resp="$(cf_api POST "/accounts/${ACCT}/pages/projects" "{\"name\":\"${PROJECT}\",\"production_branch\":\"main\"}")"
  if ! echo "$create_resp" | jq -e '.success == true' >/dev/null 2>&1; then
    echo "ERROR: Failed to create project '${PROJECT}': $(echo "$create_resp" | jq -c '.errors')" >&2
    exit 1
  fi
  echo "[pages] Created project '${PROJECT}'."
else
  echo "[pages] Project '${PROJECT}' already exists."
fi

echo "[wrangler] Deploying '${SRC_DIR}' (+ functions/) to '${PROJECT}'..."
cd "$REPO_ROOT"
CLOUDFLARE_API_TOKEN="$CF_API_TOKEN" CLOUDFLARE_ACCOUNT_ID="$ACCT" \
  npx --yes wrangler@3 pages deploy dist \
  --project-name="$PROJECT" \
  --branch=main \
  --commit-dirty=true

echo "[domain] Ensuring custom domain '${DOMAIN}' is attached..."
existing_domains="$(cf_api GET "/accounts/${ACCT}/pages/projects/${PROJECT}/domains")"
if echo "$existing_domains" | jq -e --arg d "$DOMAIN" '.result[]? | select(.name == $d)' >/dev/null 2>&1; then
  echo "[domain] '${DOMAIN}' already attached."
else
  add_resp="$(cf_api POST "/accounts/${ACCT}/pages/projects/${PROJECT}/domains" "{\"name\":\"${DOMAIN}\"}")"
  if echo "$add_resp" | jq -e '.success == true' >/dev/null 2>&1; then
    echo "[domain] Attached '${DOMAIN}'."
  elif echo "$add_resp" | jq -e '.errors[]? | (.code == 8000018 or (.message | test("already"; "i")))' >/dev/null 2>&1; then
    echo "[domain] '${DOMAIN}' already attached (API confirmed)."
  else
    echo "ERROR: Failed to attach '${DOMAIN}': $(echo "$add_resp" | jq -c '.errors')" >&2
    exit 1
  fi
fi

echo "[dns] Ensuring proxied CNAME '${DOMAIN}' -> '${TARGET_HOST}'..."
dns_resp="$(cf_api GET "/zones/${ZONE_ID}/dns_records?name=${DOMAIN}")"
existing_cnt="$(echo "$dns_resp" | jq '[.result[]? | select(.type == "CNAME" or .type == "A")] | length')"
if [[ "$existing_cnt" -gt 0 ]]; then
  echo "[dns] Existing A/CNAME found for '${DOMAIN}'."
else
  cname_resp="$(cf_api POST "/zones/${ZONE_ID}/dns_records" "{\"type\":\"CNAME\",\"name\":\"${DOMAIN}\",\"content\":\"${TARGET_HOST}\",\"proxied\":true}")"
  if ! echo "$cname_resp" | jq -e '.success == true' >/dev/null 2>&1; then
    echo "ERROR: Failed to create CNAME: $(echo "$cname_resp" | jq -c '.errors')" >&2
    exit 1
  fi
  echo "[dns] Created proxied CNAME '${DOMAIN}' -> '${TARGET_HOST}'."
fi

echo "[done] Deployment finished for https://${DOMAIN}"
