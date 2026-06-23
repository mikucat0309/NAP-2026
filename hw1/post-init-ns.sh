#!/usr/bin/env bash
set -e

. .env

docker compose exec priv_ns1 \
    keymgr ${STU_ID}.nasa import-pem /tls/csk.pem algorithm=ECDSAP256SHA256 ksk=yes zsk=yes
docker compose exec priv_ns1 \
    keymgr ${STU_ID}-sub28.1.168.192.in-addr.arpa import-pem /tls/csk.pem algorithm=ECDSAP256SHA256 ksk=yes zsk=yes
docker compose exec priv_ns1 \
    knotc reload

docker compose exec priv_ns2 \
    keymgr ${STU_ID}.nasa import-pem /tls/csk.pem algorithm=ECDSAP256SHA256 ksk=yes zsk=yes
docker compose exec priv_ns2 \
    knotc reload
