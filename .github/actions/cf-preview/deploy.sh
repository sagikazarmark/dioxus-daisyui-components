#!/usr/bin/env bash
set -euo pipefail

if [[ -z $PREVIEW_NAME && -n $PR_NUMBER ]]; then
  PREVIEW_NAME="pr-$PR_NUMBER"
fi
args=(previews deploy "${ASSETS_DIRECTORY:?}")
if [[ -n $PREVIEW_NAME ]]; then args+=("--preview-name=$PREVIEW_NAME"); fi

# The directory form also prints progress while packaging the static assets.
output=$(mktemp)
trap 'rm -f "$output"' EXIT
WRANGLER_OUTPUT_FILE_PATH="$output" ./node_modules/.bin/cf "${args[@]}"
result=$(jq -ces 'map(select(.type == "preview")) | last' "$output")
preview_id=$(jq -er '.preview_id | strings | select(test("^[a-zA-Z0-9_-]+$"))' <<<"$result")
deployment_id=$(jq -er '.deployment_id | strings | select(test("^[a-zA-Z0-9_-]+$"))' <<<"$result")
preview_urls=$(jq -c '.preview_urls // []' <<<"$result")
deployment_urls=$(jq -c '.deployment_urls // []' <<<"$result")
preview_url=$(jq -r 'first(.[] | select(test("^https?://[^[:space:]]+$"))) // ""' <<<"$preview_urls")
deployment_url=$(jq -r 'first(.[] | select(test("^https?://[^[:space:]]+$"))) // ""' <<<"$deployment_urls")
name=$(jq -r '.preview_slug // .preview_name | gsub("[[:cntrl:]`|]"; "-")' <<<"$result")

summary=$(printf '%s\n' \
  '### ☁️ Cloudflare Workers preview' \
  '' \
  '| Deployment | URL |' \
  '| --- | --- |' \
  "| Commit (\`${COMMIT:0:7}\`) | ${deployment_url:-n/a} |" \
  "| Preview (\`$name\`) | ${preview_url:-n/a} |")
{
  printf 'url=%s\ndeployment-url=%s\n' "${preview_url:-$deployment_url}" "$deployment_url"
  printf 'preview-id=%s\ndeployment-id=%s\n' "$preview_id" "$deployment_id"
  printf 'preview-urls=%s\ndeployment-urls=%s\n' "$preview_urls" "$deployment_urls"
  printf 'summary<<EOF\n%s\nEOF\n' "$summary"
} >> "$GITHUB_OUTPUT"
if [[ $WRITE_SUMMARY == true ]]; then
  printf '%s\n' "$summary" >> "$GITHUB_STEP_SUMMARY"
fi
