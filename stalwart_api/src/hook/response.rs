use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct MTAHookResponse {
    pub action: Action,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub response: Option<ResponseData>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub modifications: Vec<Modification>,
}

#[derive(Deserialize, Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub enum Action {
    Accept,
    Discard,
    Reject,
    Quarantine,
}

#[derive(Deserialize, Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ResponseData {
    pub status: u16,
    pub enhanced_status: String,
    pub message: String,
    pub disconnect: bool,
}

#[derive(Deserialize, Serialize, Debug)]
pub struct FromParameters {
    pub size: u64,
}

#[derive(Deserialize, Serialize, Debug)]
pub struct ToParameters {
    pub orcpt: String,
}

#[derive(Deserialize, Serialize, Debug)]
#[serde(tag = "type")]
pub enum Modification {
    #[serde(rename = "changeFrom")]
    ChangeFrom {
        value: String,
        parameters: Option<FromParameters>,
    },
    #[serde(rename = "addRecipient", alias = "addRcpt")]
    AddRecipient {
        value: String,
        parameters: Option<ToParameters>,
    },
    #[serde(rename = "deleteRecipient", alias = "deleteRcpt")]
    DeleteRecipient { value: String },
    #[serde(rename = "replaceContents")]
    ReplaceContents { value: String },
    #[serde(rename = "addHeader")]
    AddHeader { name: String, value: String },
    #[serde(rename = "insertHeader")]
    InsertHeader {
        index: usize,
        name: String,
        value: String,
    },
    #[serde(rename = "changeHeader")]
    ChangeHeader {
        index: usize,
        name: String,
        value: String,
    },
    #[serde(rename = "deleteHeader")]
    DeleteHeader { index: usize, name: String },
}

#[cfg(test)]
mod tests {
    use super::{Action, MTAHookResponse, Modification};

    #[test]
    fn deserializes_documented_response_example() {
        let raw = r#"{
    "action": "accept",
    "response": {
        "status": 250,
        "enhancedStatus": "2.0.0",
        "message": "Message accepted",
        "disconnect": false
    },
    "modifications": [
        {
            "type": "changeFrom",
            "value": "new@example.com",
            "parameters": {
                "size": 54321
            }
        },
        {
            "type": "addRecipient",
            "value": "tom@example.com",
            "parameters": null
        },
        {
            "type": "deleteRecipient",
            "value": "jane@foobar.org"
        },
        {
            "type": "replaceContents",
            "value": "This is the new body\r\n"
        },
        {
            "type": "addHeader",
            "name": "X-Spam-Status",
            "value": "No"
        },
        {
            "type": "insertHeader",
            "index": 1,
            "name": "X-Filtered-By",
            "value": "Custom Filter v1.1"
        },
        {
            "type": "changeHeader",
            "index": 4,
            "name": "Subject",
            "value": "This is the new subject"
        },
        {
            "type": "deleteHeader",
            "index": 1,
            "name": "X-Mailer"
        }
    ]
}"#;

        let resp: MTAHookResponse = serde_json::from_str(raw).expect("should deserialize");
        assert!(matches!(resp.action, Action::Accept));
        assert_eq!(resp.modifications.len(), 8);
        assert!(matches!(
            resp.modifications[1],
            Modification::AddRecipient { .. }
        ));
        assert!(matches!(
            resp.modifications[2],
            Modification::DeleteRecipient { .. }
        ));
    }

    #[test]
    fn accepts_rcpt_alias_names() {
        let raw = r#"{
    "action": "accept",
    "modifications": [
        {
            "type": "addRcpt",
            "value": "tom@example.com",
            "parameters": null
        },
        {
            "type": "deleteRcpt",
            "value": "jane@example.com"
        }
    ]
}"#;

        let resp: MTAHookResponse = serde_json::from_str(raw).expect("should deserialize aliases");
        assert_eq!(resp.modifications.len(), 2);
        assert!(matches!(
            resp.modifications[0],
            Modification::AddRecipient { .. }
        ));
        assert!(matches!(
            resp.modifications[1],
            Modification::DeleteRecipient { .. }
        ));
    }
}
