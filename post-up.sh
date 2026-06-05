#!/usr/bin/env bash
set -e

docker compose exec priv_ns1 \
    keymgr 24.nasa import-pem /tls/csk.pem algorithm=ECDSAP256SHA256 ksk=yes zsk=yes
docker compose exec priv_ns1 \
    keymgr 24-sub28.1.168.192.in-addr.arpa import-pem /tls/csk.pem algorithm=ECDSAP256SHA256 ksk=yes zsk=yes
docker compose exec priv_ns1 \
    knotc reload

docker compose exec priv_ns2 \
    keymgr 24.nasa import-pem /tls/csk.pem algorithm=ECDSAP256SHA256 ksk=yes zsk=yes
docker compose exec priv_ns2 \
    knotc reload
