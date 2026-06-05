FROM debian:trixie-slim

RUN <<EOF
apt update
apt install -y --no-install-recommends \
    slapd ldap-utils
rm -rf /var/lib/apt/lists/*
EOF

COPY init.sh /init.sh
COPY config/slapd.conf          /etc/ldap/slapd.conf
COPY main.ldif                  /etc/ldap/init.ldif
COPY config/schema/openssh-lpk.schema /etc/ldap/schema/openssh-lpk.schema
COPY config/schema/sudo.schema        /etc/ldap/schema/sudo.schema
COPY config/schema/fortune.schema     /etc/ldap/schema/fortune.schema

RUN chmod 0644 /etc/ldap/slapd.conf \
            /etc/ldap/init.ldif \
            /etc/ldap/schema/openssh-lpk.schema \
            /etc/ldap/schema/sudo.schema \
            /etc/ldap/schema/fortune.schema

ENTRYPOINT ["/init.sh"]
