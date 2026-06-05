# LDAP

## OpenLDAP

- Base DN: dc=<STUID>,dc=nasa
- TLS
  - Support LDAPS
  - Force TLS search
  - key: tls/key.pem
  - cert: tls/cert.pem

### Organizational Unit Naming

- People
- Group (posixGroup)
- Ppolicy
- SUDOers
- Fortune (Custom objectClass)

### Group

#### ta

GID: 10000


#### stu

GID: 20000

### People

#### generalta

DN: `uid=generalta,ou=People,<Base DN>`

- in ta group
- uid: generalta
- uid number: 10000
- homeDirectory: /u/ta/generalta
- public key: ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIMUa1AsYerXm5/QVrTZ7QxtkcCUfuXopO04xu2hOBxNY 2026 NAP
- user password: Ma2zvKHbeWFA7sj
  - password must be hashed
- mail: generalta@<STUID>.nasa


#### mailta

DN: `uid=mailta,ou=People,<Base DN>`

- in ta group
- uid: mailta
- uid number: 10001
- homeDirectory: /u/ta/mailta
- public key: ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIMUa1AsYerXm5/QVrTZ7QxtkcCUfuXopO04xu2hOBxNY 2026 NAP
- user password: Ma2zvKHbeWFA7sj
  - password must be hashed
- mail: mailta@<STUID>.nasa

#### stu

DN: `uid=stu,ou=People,<Base DN>`

- in ta group
- uid: stu
- uid number: 20000
- homeDirectory: /u/stu/stu
- public key: ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIMUa1AsYerXm5/QVrTZ7QxtkcCUfuXopO04xu2hOBxNY 2026 NAP
- user password: Ma2zvKHbeWFA7sj
  - password must be hashed
- mail: stu@<STUID>.nasa

### Access Control

- Allow generalta and mailta to manage LDAP users and groups
- Allow all users to modify their own
  - userPassword, loginShell and sshPublicKey
  - Set all other attributes as read-only
- Allow users to search all user attributes, except for other users’ password
  - that is, users can only read their own password
  - generalta can write passwords but must not be allowed to read them

## Work Station

Two workstations: workstation1 and workstation2

### Home Directory

Use docker volume `home`

### Access Control

#### Home

use pam_mkhomedir.so to auto create home directory

- Path: /u/ta, Permission: 755, Owner: root:root
- Path: /u/ta/{ta_name}, Permission: 711, Owner: {ta_name}:ta
- Path: /u/stu, Permission: 755, Owner: root:root
- Path: /u/stu/{stu_name}, Permission: 711, Owner: {stu_name}:stu

#### Command

##### ta group

- Can login (ssh) into all workstations
- Can use sudo to execute all commands
  - ex. `sudo adduser`

##### stu group

- Can login (ssh) into workstation1 only
- Only allow sudo to execute `ls` command
