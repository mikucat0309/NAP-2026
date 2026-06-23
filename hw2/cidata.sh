#!/usr/bin/env bash
set -e

ISO_DIR="iso"
mkdir -p $ISO_DIR

function k8s() {
  i="$1"
  name="k8s-$i"
  tmpdir="$(mktemp -d)"

  mkdir -p "$tmpdir"

  cat >"${tmpdir}/meta-data" <<EOF
instance-id: $name
local-hostname: $name
EOF

  cat >"$tmpdir/network-config" <<EOF
version: 2
ethernets:
  ens33:
    dhcp4: false
    dhcp6: false
    addresses:
      - 172.16.1.${i}/24
    routes:
      - to: default
        via: 172.16.1.87
    nameservers:
      addresses:
        - 1.1.1.1
        - 8.8.8.8
EOF

  cat >"${tmpdir}/user-data" <<EOF
#cloud-config
hostname: $name
fqdn: $name
ssh_pwauth: true
users:
  - name: mikucat
    sudo: ALL=(ALL) NOPASSWD:ALL
    lock_passwd: false
    plain_text_passwd: mikucat0309
    shell: /usr/bin/bash
    ssh_authorized_keys:
      - ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIKmSRYvoYU23zaO+oFNVAy+vlJoicy1goj8TUlioe+GY mikucat@hw2
  - name: judge
    sudo: ALL=(ALL) NOPASSWD:ALL
    lock_passwd: false
    plain_text_passwd: judge
    shell: /usr/bin/bash
    ssh_authorized_keys:
      - ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIHuv5e0N6yw90gqR5FbIqQAcRLERui3fqPsxmJ1Wcm3+ nasaoj-hw2
write_files:
  - path: /etc/sysctl.d/k8s.conf
    content: |
      net.bridge.bridge-nf-call-iptables: "1"
      net.bridge.bridge-nf-call-ip6tables: "1"
      net.ipv4.ip_forward: "1"
packages:
  - wireguard-tools
  - ca-certificates
  - curl
  - gpg
EOF

  mkisofs -output "$ISO_DIR/$name.iso" -volid CIDATA -joliet -rock "$tmpdir"
}

for i in 2 3 4 5 6 254; do
  k8s $i
done
