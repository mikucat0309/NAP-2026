#!/usr/bin/env sh
set -eu

mkdir -p /var/lib/sss/pipes
chmod 0755 /var/lib/sss/pipes

exec /usr/sbin/sssd -i
