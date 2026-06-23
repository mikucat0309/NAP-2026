# Homework 1

> [!CAUTION]
> This is a homework, and disable many security measure for simplicity,
> **DO NOT** use this in production or make public to internet.

## Patch Stalwart

From 0.16.0, Stalwart introduce public suffix list checking, so we need to patch [this function](https://github.com/stalwartlabs/stalwart/blob/46f03f7dad37a33048234c11884704f84e0d04e5/crates/utils/src/lib.rs#L406-L424) and rebuild it.

## Deploy

```sh
./init.sh

docker compose up -d

./post-init-ns.sh
./post-init-stalwart.sh
```

### DNS Dynamic Update

Upload TSIG key to NASA OJ

- algorithm: `hmac-sha256`
- name: `ddns`
- secret: `6KVXoHh2T+rjk/dAHXe5waHtJgNGuJo+u65qovFuR0I==`

### DNSSEC

Upload DS records to NASA OJ

```sh
dig @172.16.0.53 ${STU_ID}.nasa DNSKEY | dnssec-dsfromkey -f - ${STU_ID}.nasa
dig @172.16.0.53 ${STU_ID}-sub28.1.168.192.in-addr.arpa DNSKEY | dnssec-dsfromkey -f - ${STU_ID}-sub28.1.168.192.in-addr.arpa
```

## Folders

```
wireguard: NASA OJ generated VPN configs
tls: Shared TLS key & certs
dmz_dns: CoreDNS proxy as public NS
priv_ns1: Private view NS
priv_ns2: Public view NS
falco: Monitor OJ's executed commands
```
