#!/usr/bin/env bash
set -eo pipefail

export STALWART_URL=http://172.16.0.20:8080
export STALWART_USER=radmin
export STALWART_PASSWORD=admin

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

curl "$STALWART_URL/jmap/" \
  -u "$STALWART_USER:$STALWART_PASSWORD" \
  --json "$json"
echo

docker compose restart mail
