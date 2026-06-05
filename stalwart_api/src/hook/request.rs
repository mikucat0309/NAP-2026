use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize, Debug)]
pub struct MTAHookRequest {
    pub envelope: Envelope,
    pub message: Message,
}

#[derive(Deserialize, Serialize, Debug)]
pub struct Envelope {
    pub from: EnvelopeFrom,
}

#[derive(Deserialize, Serialize, Debug)]
pub struct EnvelopeFrom {
    pub address: String,
}

#[derive(Deserialize, Serialize, Debug)]
pub struct Message {
    pub headers: Vec<(String, String)>,
    pub contents: String,
}

#[cfg(test)]
mod tests {
    use super::MTAHookRequest;

    #[test]
    fn deserializes_v016_request_schema() {
        let raw = r#"{
  "context": {
    "stage": "data",
    "client": {
      "ip": "192.168.1.142",
      "port": 7369,
      "ptr": null,
      "helo": "[10.244.0.32]",
      "activeConnections": 1
    },
    "sasl": { "login": "admin@mail.24.nasa" },
    "server": { "name": "Stalwart v0.16.6", "port": 25, "ip": "::" },
    "queue": { "id": "4505d6de7002201" },
    "protocol": { "version": 1 }
  },
  "envelope": {
    "from": { "address": "admin@24.nasa" },
    "to": [{ "address": "admin@ta.nasa" }]
  },
  "message": {
    "headers": [
      ["Content-Type", " text/plain; charset=\"us-ascii\"\r\n"],
      ["MIME-Version", " 1.0\r\n"],
      ["Content-Transfer-Encoding", " 7bit\r\n"],
      ["Subject", " 0nR0LC1AyrLHDtrHW5VC\r\n"],
      ["From", " admin@24.nasa\r\n"],
      ["To", " admin@ta.nasa\r\n"]
    ],
    "contents": "",
    "size": 169
  }
}"#;

        let req: MTAHookRequest = serde_json::from_str(raw).expect("should deserialize");
        assert_eq!(req.envelope.from.address, "admin@24.nasa");
        assert_eq!(req.message.headers.len(), 6);
        assert_eq!(req.message.contents, "");
    }

    #[test]
    fn deserializes_request_without_sasl_and_with_tls() {
        let raw = r#"{
  "context": {
    "stage": "data",
    "client": {
      "ip": "192.168.255.1",
      "port": 50784,
      "ptr": null,
      "helo": "cac4234e30ec",
      "activeConnections": 1
    },
    "tls": {
      "version": "TLSv1.3",
      "cipher": "TLS13_AES_256_GCM_SHA384"
    },
    "server": { "name": "Stalwart v0.16.6", "port": 25, "ip": "::" },
    "queue": { "id": "45067214b800201" },
    "protocol": { "version": 1 }
  },
  "envelope": {
    "from": { "address": "admin@ta.nasa" },
    "to": [
      { "address": "admin@mail.24.nasa" },
      { "address": "test@mail.24.nasa" }
    ]
  },
  "message": {
    "headers": [
      ["Received", " from [10.244.1.51] (unknown [10.1.14.2])\r\n\tby cac4234e30ec (Postfix) with ESMTPA id 72FD1103780\r\n\tfor <local_users@24.nasa>; Thu,  4 Jun 2026 02:14:01 +0800 (CST)\r\n"],
      ["Content-Type", " text/plain; charset=\"us-ascii\"\r\n"],
      ["MIME-Version", " 1.0\r\n"],
      ["Content-Transfer-Encoding", " 7bit\r\n"],
      ["Subject", " GLFw66oM9QvJepwTJqkg\r\n"],
      ["From", " admin@ta.nasa\r\n"],
      ["To", " local_users@24.nasa\r\n"]
    ],
    "contents": "",
    "size": 349
  }
}"#;

        let req: MTAHookRequest =
            serde_json::from_str(raw).expect("should deserialize without sasl");
        assert_eq!(req.envelope.from.address, "admin@ta.nasa");
        assert_eq!(req.message.headers.len(), 7);
        assert_eq!(req.message.contents, "");
    }
}
