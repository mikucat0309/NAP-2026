use std::{env, time::Instant};

use axum::{
    Json, Router,
    body::{Body, to_bytes},
    extract::{Path, Request, State},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{delete, post},
};
use regex::Regex;
use reqwest::StatusCode;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use stalwart_api::hook::response::{Action, MTAHookResponse, Modification, ResponseData};
use stalwart_api::{hook::request::MTAHookRequest, jmap::JmapClient};
use tokio::signal;

#[derive(Clone, Debug)]
struct AppState {
    client: JmapClient,
    domain: String,
}

impl AppState {
    fn new(token: String, domain: String) -> Self {
        let client = JmapClient::new("http://127.0.0.1:8080/jmap/", &token);
        Self {
            client: client,
            domain: domain,
        }
    }
}

#[tokio::main]
async fn main() {
    let token = env::var("STALWART_API_TOKEN").expect("Please set STALWART_API_TOKEN");
    let domain = env::var("STALWART_DOMAIN").expect("Please set STALWART_DOMAIN");
    let app = Router::new()
        .route("/list/create", post(create_list))
        .route("/list/{name}", delete(delete_list))
        .route("/filter", post(filter))
        .layer(middleware::from_fn(log_request))
        .with_state(AppState::new(token, domain));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:8000").await.unwrap();
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .unwrap();
}

async fn log_request(req: Request, next: Next) -> Response {
    let method = req.method().clone();
    let path = req.uri().path().to_owned();
    let start = Instant::now();

    let (parts, body) = req.into_parts();
    let body_bytes = match to_bytes(body, usize::MAX).await {
        Ok(bytes) => bytes,
        Err(err) => {
            eprintln!("{} {} body read failed: {}", method, path, err);
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                "failed to read request body",
            )
                .into_response();
        }
    };

    let body_text = String::from_utf8_lossy(&body_bytes);
    eprintln!("{} {} body: {}", method, path, body_text);

    let req = Request::from_parts(parts, Body::from(body_bytes));
    let response = next.run(req).await;
    let status = response.status();
    let (parts, body) = response.into_parts();
    let body_bytes = match to_bytes(body, usize::MAX).await {
        Ok(bytes) => bytes,
        Err(err) => {
            eprintln!("{} {} response body read failed: {}", method, path, err);
            return Response::from_parts(parts, Body::empty());
        }
    };
    let body_text = String::from_utf8_lossy(&body_bytes);
    let elapsed = start.elapsed();

    eprintln!("{} {} response body: {}", method, path, body_text);
    eprintln!("{} {} -> {} ({:?})", method, path, status.as_u16(), elapsed);

    Response::from_parts(parts, Body::from(body_bytes))
}

async fn shutdown_signal() {
    let ctrl_c = async {
        signal::ctrl_c()
            .await
            .expect("failed to install Ctrl+C handler");
    };
    let terminate = async {
        signal::unix::signal(signal::unix::SignalKind::terminate())
            .expect("failed to install signal handler")
            .recv()
            .await;
    };

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
}

#[derive(Deserialize, Serialize, Debug)]
struct CreateList {
    name: String,
    members: Vec<String>,
}

async fn create_list(
    State(state): State<AppState>,
    Json(body): Json<CreateList>,
) -> Result<impl IntoResponse, String> {
    let mail_domain = format!("mail.{}", state.domain);
    let members = body
        .members
        .iter()
        .flat_map(|s| vec![
          format!("{}@{}", s, state.domain),
          format!("{}@{}", s, mail_domain),
        ])
        .map(|s| (s, Value::Bool(true)))
        .collect::<Map<String, Value>>();

    let mail_domain_query = state
        .client
        .query("Domain", json!({ "filter": { "name": mail_domain } }))
        .await
        .map_err(|e| e.to_string())?;

    let mail_domain_id = mail_domain_query
        .get("methodResponses")
        .and_then(|v| v.as_array())
        .and_then(|responses| responses.first())
        .and_then(|response| response.as_array())
        .and_then(|response| response.get(1))
        .and_then(|response| response.get("ids"))
        .and_then(|ids| ids.as_array())
        .and_then(|ids| ids.get(0))
        .and_then(|id| id.as_str())
        .ok_or_else(|| "failed to get mail domain ID".to_owned())?;

    let apex_domain_query = state
        .client
        .query("Domain", json!({ "filter": { "name": state.domain } }))
        .await
        .map_err(|e| e.to_string())?;

    let apex_domain_id = apex_domain_query
        .get("methodResponses")
        .and_then(|v| v.as_array())
        .and_then(|responses| responses.first())
        .and_then(|response| response.as_array())
        .and_then(|response| response.get(1))
        .and_then(|response| response.get("ids"))
        .and_then(|ids| ids.as_array())
        .and_then(|ids| ids.get(0))
        .and_then(|id| id.as_str())
        .ok_or_else(|| "failed to get apex domain ID".to_owned())?;

    let created = state
        .client
        .set(
            "MailingList",
            json!({
                "create": {
                    "new1": {
                        "name": body.name,
                        "domainId": mail_domain_id,
                        "recipients": members,
                        "aliases": {
                            "0": {
                                "description": Value::Null,
                                "domainId": apex_domain_id,
                                "enabled": true,
                                "name": body.name
                            }
                        }
                    }
                }
            }),
        )
        .await
        .map_err(|e| e.to_string())?;

    Ok((StatusCode::CREATED, Json(created)))
}

async fn delete_list(
    State(state): State<AppState>,
    Path(name): Path<String>,
) -> Result<impl IntoResponse, String> {
    let email_address = format!("{}@{}", name, state.domain);
    let query = state
        .client
        .query(
            "MailingList",
            json!({ "filter": { "text": &email_address } }),
        )
        .await
        .map_err(|e| e.to_string())?;

    let ids = query
        .get("methodResponses")
        .and_then(|v| v.as_array())
        .and_then(|responses| responses.first())
        .and_then(|response| response.as_array())
        .and_then(|response| response.get(1))
        .and_then(|response| response.get("ids"))
        .and_then(|ids| ids.as_array())
        .ok_or_else(|| "failed to query mailing lists".to_owned())?
        .iter()
        .filter_map(|id| id.as_str().map(ToOwned::to_owned))
        .collect::<Vec<_>>();

    if ids.is_empty() {
        return Err(format!("mailing list {} not found", email_address));
    }

    let mailing_lists = state
        .client
        .get("MailingList", json!({ "ids": ids }))
        .await
        .map_err(|e| e.to_string())?;

    let list_id = mailing_lists
        .get("methodResponses")
        .and_then(|v| v.as_array())
        .and_then(|responses| responses.first())
        .and_then(|response| response.as_array())
        .and_then(|response| response.get(1))
        .and_then(|response| response.get("list"))
        .and_then(|list| list.as_array())
        .and_then(|lists| {
            lists.iter().find(|entry| {
                entry.get("emailAddress").and_then(|value| value.as_str())
                    == Some(email_address.as_str())
            })
        })
        .and_then(|entry| entry.get("id"))
        .and_then(|id| id.as_str())
        .ok_or_else(|| format!("mailing list {} not found", email_address))?;

    let deleted = state
        .client
        .set("MailingList", json!({ "destroy": [list_id] }))
        .await
        .map_err(|e| e.to_string())?;

    Ok((StatusCode::OK, Json(deleted)))
}

async fn filter(Json(req): Json<MTAHookRequest>) -> Json<MTAHookResponse> {
    let mut mods: Vec<Modification> = vec![];
    let headers = &req.message.headers;
    let subject_index = headers
        .iter()
        .position(|x| x.0 == "Subject")
        .expect("subject not found");
    let subject = &headers[subject_index].1;

    if subject.contains("[SPAM]") {
        let resp = MTAHookResponse {
            action: Action::Reject,
            response: Some(ResponseData {
                status: 550,
                enhanced_status: "5.7.1".to_owned(),
                message: "Spam".to_owned(),
                disconnect: false,
            }),
            modifications: mods,
        };
        return Json(resp);
    }

    let from = req.envelope.from.address;
    let from_user = from.split_once("@").expect("invalid mail").0;
    // related source code
    // https://github.com/stalwartlabs/stalwart/blob/0fdcdd4f8790801fd4a33910263db2c5eac1221d/crates/smtp/src/inbound/milter/message.rs#L435
    if from_user == "test" {
        mods.push(Modification::ChangeHeader {
            index: 1,
            name: "Subject".to_owned(),
            value: format!("[TEST]{subject}"),
        });
    }

    let pattern = Regex::new(r"[A-Z]\d{9}").expect("invalid regex");
    if pattern.is_match(&req.message.contents) {
        let new_contents = pattern.replace_all(&req.message.contents, "***");
        mods.push(Modification::ReplaceContents {
            value: new_contents.into_owned(),
        });
    }

    let resp = MTAHookResponse {
        action: Action::Accept,
        response: Some(ResponseData {
            status: 250,
            enhanced_status: "2.0.0".to_owned(),
            message: "Message accepted".to_owned(),
            disconnect: false,
        }),
        modifications: mods,
    };
    Json(resp)
}
