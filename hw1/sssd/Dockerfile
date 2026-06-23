FROM debian:trixie-slim

RUN <<EOF
apt update
apt install -y --no-install-recommends \
  sssd-common sssd-ldap
rm -rf /var/lib/apt/lists/*
EOF

COPY --chmod=600 sssd.conf /etc/sssd/sssd.conf

RUN <<EOF
mkdir -p /var/lib/sss/pipes
chmod 755 /var/lib/sss/pipes
EOF

ENTRYPOINT ["/usr/sbin/sssd", "-i"]
