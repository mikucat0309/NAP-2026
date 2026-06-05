#!/usr/bin/env sh
set -eu

mkdir -p /run/sshd
chmod 0755 /run/sshd

mkdir -p /var/lib/sss/pipes
chmod 0755 /var/lib/sss/pipes || true

exec /usr/sbin/sshd -D
