#!/usr/bin/sh
set -eu

CONF=/etc/ldap/slapd.conf
LDIF=/etc/ldap/init.ldif
DATA=/var/lib/openldap/openldap-data

mkdir -p "$DATA"
chown -R openldap:openldap "$DATA" 2>/dev/null || true

if [ ! -f "$DATA/data.mdb" ]; then
    echo "[init] empty database, loading $LDIF"
    slapadd -f "$CONF" -l "$LDIF"
    chown -R openldap:openldap "$DATA" 2>/dev/null || true
fi

exec slapd -u openldap -g openldap -h "ldap:/// ldaps:///" -f "$CONF" -d 0
