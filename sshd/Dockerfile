FROM debian:trixie-slim

RUN <<EOF
apt update
apt install -y --no-install-recommends \
    openssh-server \
    libpam-sss libnss-sss libsss-sudo libnss-sudo \
    libpam-modules \
    sssd-tools \
    sudo
rm -rf /var/lib/apt/lists/*
EOF

COPY sshd_config /etc/ssh/sshd_config
COPY nsswitch.conf /etc/nsswitch.conf
COPY pam.d/sshd    /etc/pam.d/sshd
COPY pam.d/sudo    /etc/pam.d/sudo
COPY entrypoint.sh /entrypoint.sh

RUN chmod 0755 /entrypoint.sh \
 && sed -i '/^sudoers:/d' /etc/nsswitch.conf \
 && echo 'sudoers:        files sss' >> /etc/nsswitch.conf

EXPOSE 22
ENTRYPOINT ["/entrypoint.sh"]
