use crate::error_types::{InfraiApiError, ServiceError};
use reqwest::{Method, StatusCode};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::env;
use tokio::time::{sleep, Duration};

const BASE_URL: &str = "https://api.infrai.cc/v1";

#[derive(Clone)]
pub struct InfraiClient {
    http: reqwest::Client,
    api_key: String,
}

#[derive(Debug, Deserialize)]
struct Envelope<T> {
    ok: bool,
    data: Option<T>,
    error: Option<EnvelopeError>,
    metadata: Option<Value>,
}

#[derive(Debug, Deserialize)]
struct EnvelopeError {
    code: String,
    message: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SessionRecord {
    pub id: String,
}

#[derive(Debug, Deserialize)]
struct SessionListResponse {
    items: Vec<SessionRecord>,
}

impl InfraiClient {
    pub fn from_env() -> Result<Self, ServiceError> {
        let api_key = env::var("INFRAI_API_KEY").map_err(|_| ServiceError::MissingEnv("INFRAI_API_KEY"))?;
        Ok(Self {
            http: reqwest::Client::new(),
            api_key,
        })
    }

    async fn send<T: DeserializeOwned>(
        &self,
        method: Method,
        path: &str,
        body: Option<Value>,
    ) -> Result<T, ServiceError> {
        let mut attempt = 0u32;
        loop {
            let mut request = self
                .http
                .request(method.clone(), format!("{BASE_URL}{path}"))
                .bearer_auth(&self.api_key)
                .header("accept", "application/json");

            if let Some(ref json_body) = body {
                request = request.header("content-type", "application/json").json(json_body);
            }

            let response = request.send().await?;
            let status = response.status();
            let bytes = response.bytes().await?;
            let env: Envelope<T> = serde_json::from_slice(&bytes)?;
            let _ = &env.metadata;

            if !env.ok {
                let api_error = env.error.unwrap_or(EnvelopeError {
                    code: "unknown_error".to_string(),
                    message: "request failed".to_string(),
                });
                return Err(ServiceError::Api(InfraiApiError {
                    code: api_error.code,
                    message: api_error.message,
                    status: status.as_u16(),
                }));
            }

            if status == StatusCode::TOO_MANY_REQUESTS && attempt < 3 {
                let retry_after = response_retry_after_seconds(&bytes).unwrap_or(1);
                sleep(Duration::from_secs(retry_after)).await;
                attempt += 1;
                continue;
            }

            if status.is_server_error() {
                return Err(ServiceError::HttpStatus(status));
            }

            return env.data.ok_or(ServiceError::Serde(serde_json::Error::io(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "missing data field",
            ))));
        }
    }

    pub async fn auth_session_list_for_user(&self, user_id: &str) -> Result<Vec<SessionRecord>, ServiceError> {
        let response: SessionListResponse = self.send(
            Method::GET,
            &format!("/auth/session/list_for_user/{user_id}"),
            None,
        )
        .await
        ?;
        Ok(response.items)
    }

    pub async fn auth_session_revoke(&self, session_id: &str) -> Result<Value, ServiceError> {
        self.send(
            Method::POST,
            &format!("/auth/session/revoke/{session_id}"),
            Some(serde_json::json!({ "session_id": session_id })),
        )
        .await
    }

    pub async fn account_keys_revoke(&self, id: &str) -> Result<Value, ServiceError> {
        self.send(Method::DELETE, &format!("/account/keys/revoke/{id}"), None)
            .await
    }
}

fn response_retry_after_seconds(_bytes: &[u8]) -> Option<u64> {
    None
}
