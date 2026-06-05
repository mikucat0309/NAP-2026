#!/usr/bin/env bash
set -eo pipefail

export PATH="$PATH:$(pwd)/bin"
export STALWART_URL=http://172.16.0.20:8080
export STALWART_USER=radmin
export STALWART_PASSWORD=admin

cat stalwart/snapshot/destroy.json stalwart/snapshot/stage1/*.json | jq -rc | stalwart-cli apply --stdin
sleep 1
docker compose restart mail
sleep 3
cat stalwart/snapshot/stage2/*.json | jq -rc | stalwart-cli apply --stdin
