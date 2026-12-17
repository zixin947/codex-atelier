//! Atelier 页面访问本机引擎管理接口的通道。
//!
//! 管理密钥只在 Rust 侧：页面经 `engine_request` 提交路径与 JSON，这里附加 Cookie 与来源后
//! 转发给 127.0.0.1 上的引擎。只放行 `/api/` 下的 GET 与 POST，其余一律拒绝且不触达引擎。
use super::GatewayState;
use tauri::State;

#[derive(Debug, serde::Serialize)]
pub struct EngineReply {
    status: u16,
    data: serde_json::Value,
}

/// 引擎管理服务的地址与认证材料，由 `management_url()` 给出的地址解析而来。
pub(super) struct Credentials {
    pub url: url::Url,
    pub cookie: String,
    pub origin: String,
    pub port: u16,
}

pub(super) fn credentials(address: &str) -> Result<Credentials, String> {
    let url = url::Url::parse(address).map_err(|_| "引擎管理地址无效。")?;
    let port = match (url.scheme(), url.host_str(), url.port()) {
        ("http", Some("127.0.0.1"), Some(port)) => port,
        _ => return Err("引擎管理服务必须由本机引擎提供。".into()),
    };
    let key = url
        .query_pairs()
        .find(|(name, _)| name == "k")
        .map(|(_, value)| value.into_owned())
        .ok_or("引擎管理认证材料缺失。")?;
    Ok(Credentials {
        cookie: format!("magpie_web_{port}={key}"),
        origin: url.origin().ascii_serialization(),
        url,
        port,
    })
}

#[tauri::command]
pub fn engine_ready(app: tauri::AppHandle, state: State<'_, GatewayState>) -> Result<(), String> {
    state.get(&app)?.engine.management_url().map(|_| ())
}

#[tauri::command]
pub async fn engine_request(
    app: tauri::AppHandle,
    state: State<'_, GatewayState>,
    method: String,
    path: String,
    body: Option<serde_json::Value>,
) -> Result<EngineReply, String> {
    let gateway = state.get(&app)?;
    let address = gateway.engine.management_url()?;
    send(&gateway.ui_client, &address, &method, &path, body).await
}

async fn send(
    client: &reqwest::Client,
    address: &str,
    method: &str,
    path: &str,
    body: Option<serde_json::Value>,
) -> Result<EngineReply, String> {
    let method = match method {
        "GET" => reqwest::Method::GET,
        "POST" => reqwest::Method::POST,
        _ => return Err("引擎接口只接受读取与提交。".into()),
    };
    let lowered = path.to_ascii_lowercase();
    if !path.starts_with("/api/")
        || path.contains("..")
        || lowered.contains("%2e")
        || path.contains(['\\', '#'])
    {
        return Err("引擎接口路径无效。".into());
    }
    let Credentials {
        mut url,
        cookie,
        origin,
        ..
    } = credentials(address)?;
    let (route, query) = path.split_once('?').unwrap_or((path, ""));
    url.set_path(route);
    url.set_query((!query.is_empty()).then_some(query));
    if !url.path().starts_with("/api/") {
        return Err("引擎接口路径无效。".into());
    }
    let mut outgoing = client
        .request(method, url)
        .header("Cookie", cookie)
        .header("Origin", origin);
    if let Some(body) = body {
        outgoing = outgoing.json(&body);
    }
    let response = outgoing
        .send()
        .await
        .map_err(|_| "引擎连接失败，请重新打开网关。")?;
    let status = response.status().as_u16();
    let text = response.text().await.map_err(|_| "引擎响应中断。")?;
    let data = serde_json::from_str(&text).unwrap_or(serde_json::Value::String(text));
    Ok(EngineReply { status, data })
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        http::{HeaderMap, StatusCode},
        routing::{get, post},
        Router,
    };

    #[tokio::test]
    async fn rejects_paths_and_methods_outside_the_api_before_contacting_the_engine() {
        // 地址指向不存在的端口：任何误转发都会以连接失败的错误暴露出来。
        let client = reqwest::Client::builder().no_proxy().build().unwrap();
        for (method, path) in [
            ("DELETE", "/api/providers"),
            ("PUT", "/api/providers"),
            ("GET", "/"),
            ("GET", "/_magpie/plugin/x/index.html"),
            ("GET", "/api/../plugins/routing/client.js"),
            ("GET", "/api/%2E%2E/start.js"),
            ("GET", "/api\\providers"),
            ("GET", "api/providers"),
        ] {
            let error = send(&client, "http://127.0.0.1:1/?k=fixture", method, path, None)
                .await
                .unwrap_err();
            assert!(
                error == "引擎接口只接受读取与提交。" || error == "引擎接口路径无效。",
                "{method} {path}: {error}"
            );
        }
    }

    #[test]
    fn credentials_come_only_from_a_loopback_engine_address() {
        let found = credentials("http://127.0.0.1:41234/?k=secret").unwrap();
        assert_eq!(found.cookie, "magpie_web_41234=secret");
        assert_eq!(found.origin, "http://127.0.0.1:41234");
        assert_eq!(found.port, 41234);
        for address in [
            "https://127.0.0.1:41234/?k=secret",
            "http://example.com:41234/?k=secret",
            "http://127.0.0.1/?k=secret",
            "http://127.0.0.1:41234/",
        ] {
            assert!(credentials(address).is_err(), "{address}");
        }
    }

    #[tokio::test]
    async fn forwards_with_engine_credentials_and_reports_status_and_body() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let app = Router::new()
            .route(
                "/api/provider/save",
                post(move |headers: HeaderMap, body: String| async move {
                    assert_eq!(headers["cookie"], format!("magpie_web_{port}=fixture"));
                    assert_eq!(headers["origin"], format!("http://127.0.0.1:{port}"));
                    assert_eq!(headers["content-type"], "application/json");
                    body
                }),
            )
            .route(
                "/api/gateway/trace",
                get(|query: axum::extract::RawQuery| async move {
                    axum::Json(serde_json::json!({ "query": query.0 }))
                }),
            )
            .route(
                "/api/groups/save",
                post(|| async { (StatusCode::BAD_REQUEST, "name taken") }),
            );
        let task = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        let client = reqwest::Client::builder().no_proxy().build().unwrap();
        let address = format!("http://127.0.0.1:{port}/?k=fixture");

        let saved = send(
            &client,
            &address,
            "POST",
            "/api/provider/save",
            Some(serde_json::json!({ "id": "harbor" })),
        )
        .await
        .unwrap();
        assert_eq!(saved.status, 200);
        assert_eq!(saved.data, serde_json::json!({ "id": "harbor" }));

        let trace = send(&client, &address, "GET", "/api/gateway/trace?after=3&wait=1", None)
            .await
            .unwrap();
        assert_eq!(trace.data["query"], "after=3&wait=1");

        let refused = send(&client, &address, "POST", "/api/groups/save", None)
            .await
            .unwrap();
        assert_eq!(refused.status, 400);
        assert_eq!(refused.data, serde_json::json!("name taken"));
        task.abort();
    }
}
