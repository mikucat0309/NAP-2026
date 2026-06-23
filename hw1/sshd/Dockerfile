FROM debian:trixie-slim

RUN <<EOF
apt update
apt install -y --no-install-recommends \
    openssh-server sssd-common libpam-sss libnss-sss sudo libsss-sudo \
    ldap-utils
rm -rf /var/lib/apt/lists/*
EOF

COPY --chmod=644 sshd1_config /etc/ssh/sshd_config
COPY --chmod=644 nsswitch.conf /etc/nsswitch.conf
COPY --chmod=644 common-session /etc/pam.d/common-session
COPY --chmod=644 ldap.conf /etc/ldap/ldap.conf
RUN chmod 755 /etc/ldap

EXPOSE 22
ENTRYPOINT ["/usr/sbin/sshd", "-D", "-E", "/dev/stderr"]
