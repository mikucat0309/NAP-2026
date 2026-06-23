#!/usr/bin/env bash
set -e

. .env

mkdir -p tls
if [[ ! -f tls/csk.pem ]]; then
  openssl ecparam -name prime256v1 -genkey -noout \
    | openssl pkcs8 -topk8 -nocrypt -out tls/csk.pem
fi
if [[ ! -f tls/key.pem && ! -f tls/key.pem ]]; then
  openssl req -x509 \
    -newkey rsa:2048 -noenc -keyout tls/key.pem \
    -out tls/cert.pem -days 365 \
    -subj "/CN=$STU_ID.nasa" -addext "subjectAltName = DNS:$STU_ID.nasa, DNS:*.$STU_ID.nasa"
fi
