# NAP HW1

## Init

```sh
./init.sh
```

### Deploy

```sh
docker compose up -d
```

### DNS Dynamic Update

Upload TSIG key to NASA OJ

- algorithm: `hmac-sha256`
- name: `ddns`
- secret: `6KVXoHh2T+rjk/dAHXe5waHtJgNGuJo+u65qovFuR0I==`

### DNSSEC

Upload DS records to NASA OJ

```sh
dig @172.16.0.53 24.nasa DNSKEY | dnssec-dsfromkey -f - 24.nasa
dig @172.16.0.53 24-sub28.1.168.192.in-addr.arpa DNSKEY | dnssec-dsfromkey -f - 24-sub28.1.168.192.in-addr.arpa
```

## LDAP

Independent compose file (`docker-compose-ldap.yaml`): runs an OpenLDAP
server on `ldaps://24.nasa:636`, two `sssd` containers (one per
workstation) that act as NSS/PAM/ssh/sudo providers, and two sshd
workstations whose pid + network namespaces are joined to their
respective sssd container. The SSSD unix socket is shared with the
sshd container via a named docker volume.

```sh
docker compose -f docker-compose-ldap.yaml build
docker compose -f docker-compose-ldap.yaml up -d
```

The OpenLDAP image auto-loads `./openldap/main.ldif` on first start
into a `ldap_data` volume; subsequent restarts reuse the data. The
SSHA password hash for the three test users is embedded in the LDIF.

Test users (uid / password `Ma2zvKHbeWFA7sj`):

- `generalta` (uid 10000, ta group) — full sudo
- `mailta` (uid 10001, ta group) — full sudo
- `stu` (uid 20000, stu group) — `sudo /usr/bin/ls` only

Login keys are the ed25519 key in `spec/ldap.md`.

