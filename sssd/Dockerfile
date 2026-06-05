FROM debian:trixie-slim

RUN <<EOF
apt update
apt install -y --no-install-recommends \
    sssd sssd-ldap ca-certificates
rm -rf /var/lib/apt/lists/*
EOF

COPY sssd.conf /etc/sssd/sssd.conf
COPY nsswitch.conf /etc/nsswitch.conf
COPY entrypoint.sh /entrypoint.sh

RUN chmod 0600 /etc/sssd/sssd.conf \
 && chmod 0755 /entrypoint.sh

ENTRYPOINT ["/entrypoint.sh"]
