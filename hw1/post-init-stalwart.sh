#!/usr/bin/env bash
set -e

. .env

export STALWART_URL=http://172.16.0.20:8080
export STALWART_USER=radmin
export STALWART_PASSWORD=admin

sleep 1
json='{
  "using": ["urn:ietf:params:jmap:core", "urn:stalwart:jmap"],
  "methodCalls": [
    [
      "x:Bootstrap/set",
      {
        "accountId": "d333333",
        "update": {
          "singleton": {
            "blobStore": { "@type": "Default" },
            "dataStore": {
              "@type": "RocksDb",
              "blobSize": 16834,
              "bufferSize": 134217728,
              "path": "/var/lib/stalwart/",
              "poolWorkers": null
            },
            "directory": { "@type": "Internal" },
            "dnsServer": { "@type": "Manual" },
            "generateDkimKeys": false,
            "inMemoryStore": { "@type": "Default" },
            "requestTlsCertificate": false,
            "searchStore": { "@type": "Default" },
            "tracer": {
              "@type": "Stdout",
              "buffered": true,
              "enable": true,
              "eventsPolicy": "exclude",
              "level": "debug"
            },
            "serverHostname": "mail.example.org",
            "defaultDomain": "example.org"
          }
        }
      },
      "0"
    ]
  ]
}'
curl "$STALWART_URL/jmap/" -u "$STALWART_USER:$STALWART_PASSWORD" --json "$json"
echo
sleep 1
docker compose restart stalwart
sleep 1

sed -i "s/# STALWART_RECOVERY_MODE/STALWART_RECOVERY_MODE/g" docker-compose.yaml
docker compose up -d
sleep 1
cat stalwart/snapshot/destroy.json stalwart/snapshot/stage1/*.json | jq -rc | stalwart-cli apply --stdin
sleep 1
docker compose restart stalwart
sleep 1

cat stalwart/snapshot/stage2/*.json | jq -rc | stalwart-cli apply --stdin
sleep 1
sed -i 's/STALWART_RECOVERY_MODE/# STALWART_RECOVERY_MODE/' docker-compose.yaml
docker compose up -d
sleep 3

echo "trigger LDAP sync"
printf "a001 LOGIN admin admin\r\na002 LOGOUT\r\n" | nc -w 3 192.168.1.133 143 >/dev/null
sleep 1
# first account ID is c
echo "grant role Admin to user admin"
stalwart-cli update Account c --field 'roles={"@type": "Admin"}'
sleep 1
echo "fetch API key"
key=$(stalwart-cli --user admin create ApiKey \
  --field 'permissions={"@type":"Inherit"}' \
  --field 'description="Mailing List"' \
  | tee | grep Secret | sed 's/^.*: //')
echo "key: $key"
sed -i "s/STALWART_API_TOKEN:.*/STALWART_API_TOKEN: ${key}/" docker-compose.yaml
docker compose up -d
