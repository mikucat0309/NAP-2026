use anyhow::Result;
use reqwest::Client;
use reqwest::header::{AUTHORIZATION, CONTENT_TYPE, HeaderMap, HeaderValue};
use serde_json::{Value, json};

#[derive(Clone, Debug)]
pub struct JmapClient {
    client: Client,
    endpoint: String,
}

impl JmapClient {
    pub fn new(endpoint: &str, token: &str) -> Self {
        let mut headers = HeaderMap::new();
        let header_value = HeaderValue::from_str(&format!("Bearer {token}")).unwrap();
        headers.insert(AUTHORIZATION, header_value);
        headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
        let client = Client::builder()
            .default_headers(headers)
            .build()
            .expect("failed to build HTTP client");
        Self {
            client: client,
            endpoint: endpoint.to_owned(),
        }
    }

    fn request_object(method: &str, type_: &str, args: Value, id: &str) -> Value {
        json!([format!("x:{type_}/{method}"), args, id])
    }

    pub fn query_object(type_: &str, args: Value, id: &str) -> Value {
        Self::request_object("query", type_, args, id)
    }

    pub fn get_object(type_: &str, args: Value, id: &str) -> Value {
        Self::request_object("get", type_, args, id)
    }

    pub fn set_object(type_: &str, args: Value, id: &str) -> Value {
        Self::request_object("set", type_, args, id)
    }

    fn payload(method_calls: Vec<Value>) -> Value {
        json!({
            "using": [
                "urn:ietf:params:jmap:core",
                "urn:stalwart:jmap"
            ],
            "methodCalls": Value::Array(method_calls)
        })
    }

    pub async fn query(&self, type_: &str, args: Value) -> Result<Value> {
        let payload = Self::payload(vec![Self::query_object(type_, args, "c1")]);
        let v: Value = self
            .client
            .post(&self.endpoint)
            .json(&payload)
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;

        Ok(v)
    }

    pub async fn get(&self, type_: &str, args: Value) -> Result<Value> {
        let payload = Self::payload(vec![Self::get_object(type_, args, "c1")]);
        let v: Value = self
            .client
            .post(&self.endpoint)
            .json(&payload)
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;

        Ok(v)
    }

    pub async fn set(&self, type_: &str, args: Value) -> Result<Value> {
        let payload = Self::payload(vec![Self::set_object(type_, args, "c1")]);
        let v: Value = self
            .client
            .post(&self.endpoint)
            .json(&payload)
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;

        Ok(v)
    }
}
