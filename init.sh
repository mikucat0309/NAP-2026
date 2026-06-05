#!/usr/bin/env bash
set -e

mkdir -p tls
if [[ ! -f tls/csk.pem && ! -f tls/key.pem && ! -f tls/key.pem ]]; then
  openssl ecparam -name prime256v1 -genkey -noout \
    | openssl pkcs8 -topk8 -nocrypt -out tls/csk.pem
  openssl req -x509 \
    -newkey ed25519 -noenc -keyout tls/key.pem \
    -out tls/cert.pem -days 365 \
    -subj "/CN=24.nasa" -addext "subjectAltName = DNS:24.nasa, DNS:*.24.nasa"
fi
