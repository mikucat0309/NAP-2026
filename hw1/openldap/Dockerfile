FROM vegardit/openldap:2.6.10

RUN <<EOF
apt update
apt install --no-install-recommends -y slapd-contrib
rm -rf /var/lib/apt/lists/*
EOF

RUN <<EOF
# Insert otp module
sed -i '/ldif modify.*-Y EXTERNAL \/opt\/ldifs\/init_mdb_acls.ldif/i\  ldif add    -Y EXTERNAL /opt/ldifs/init_module_otp.ldif' /opt/run.sh
# Insert sssvlv module
sed -i '/ldif modify.*-Y EXTERNAL \/opt\/ldifs\/init_mdb_acls.ldif/i\  ldif add    -Y EXTERNAL /opt/ldifs/init_module_sssvlv.ldif' /opt/run.sh
# Insert fortune schema
sed -i '/ldif add.*-Y EXTERNAL \/opt\/ldifs\/schema_ldapPublicKey.ldif/a\  ldif add    -Y EXTERNAL /opt/ldifs/schema_fortune.ldif' /opt/run.sh
# Insert stalwart schema
sed -i '/ldif add.*-Y EXTERNAL \/opt\/ldifs\/schema_fortune.ldif/a\  ldif add    -Y EXTERNAL /opt/ldifs/schema_stalwart.ldif' /opt/run.sh
# Disable the plaintext LDAP
sed -i 's|ldap:/// ldapi:///|ldapi:///|g' /opt/run.sh
EOF

COPY init_module_ppolicy.ldif /opt/ldifs/init_module_ppolicy.ldif
COPY init_module_otp.ldif /opt/ldifs/init_module_otp.ldif
COPY init_module_sssvlv.ldif /opt/ldifs/init_module_sssvlv.ldif
COPY schema_fortune.ldif /opt/ldifs/schema_fortune.ldif
COPY schema_stalwart.ldif /opt/ldifs/schema_stalwart.ldif
