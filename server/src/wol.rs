// 远程唤醒（WOL）代理：客户端经 hbbs 请求唤醒离线电脑。
// hbbs 与 shell-dock 同机，这里带内网令牌调用 shell-dock 的 /api/internal/wol，
// 由 shell-dock 经已有 SSH 隧道在局域网路由器上执行 etherwake 发魔术包。
// 全程出站/回环连接，家庭侧无需开放任何公网端口。
use hbb_common::{log, rendezvous_proto::*};

fn normalize_mac(value: &str) -> Option<String> {
    let m = value.trim().to_lowercase().replace('-', ":");
    let parts: Vec<&str> = m.split(':').collect();
    if parts.len() != 6 {
        return None;
    }
    if parts
        .iter()
        .all(|p| p.len() == 2 && p.chars().all(|c| c.is_ascii_hexdigit()))
    {
        Some(m)
    } else {
        None
    }
}

pub async fn handle_wol_request(
    req: WolRequest,
    server_key: &str,
    pm: &crate::peer::PeerMap,
) -> WolResponse {
    let mut resp = WolResponse::new();
    // 与 PunchHoleRequest 一致的 key 校验："-"/"_" 在 hbbs 内部会被替换为生成的
    // 公钥（仅用于加密握手，不做准入限制），故这三种取值都视为开放。
    let open = server_key.is_empty() || server_key == "-" || server_key == "_";
    if !open && req.key != server_key {
        resp.ok = false;
        resp.error = "key mismatch".to_owned();
        return resp;
    }
    // mac 直传优先；为空时按目标 ID 从客户端注册上报的 MAC 列表解析。
    let mut mac = normalize_mac(&req.mac);
    if mac.is_none() && !req.id.is_empty() {
        if let Some(peer) = pm.get(&req.id).await {
            let macs = peer.read().await.info.macs.clone();
            mac = macs.split(',').find_map(|m| normalize_mac(m));
        }
        if mac.is_none() {
            resp.ok = false;
            resp.error = format!("no reported mac for id {}; client too old or never registered", req.id);
            return resp;
        }
    }
    let mac = match mac {
        Some(m) => m,
        None => {
            resp.ok = false;
            resp.error = "invalid mac and no id".to_owned();
            return resp;
        }
    };
    let token = std::env::var("INTERNAL_WOL_TOKEN").unwrap_or_default();
    if token.is_empty() {
        resp.ok = false;
        resp.error = "server INTERNAL_WOL_TOKEN not configured".to_owned();
        return resp;
    }
    let url = std::env::var("WOL_PROXY_URL")
        .unwrap_or_else(|_| "http://127.0.0.1:18088/api/internal/wol".to_owned());
    let mut body = serde_json::json!({ "mac": mac });
    if !req.device.is_empty() {
        body["deviceName"] = serde_json::Value::String(req.device.clone());
    }
    let client = match reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(20))
        .build()
    {
        Ok(c) => c,
        Err(e) => {
            resp.ok = false;
            resp.error = format!("http client error: {e}");
            return resp;
        }
    };
    match client
        .post(&url)
        .header("x-internal-token", token)
        .json(&body)
        .send()
        .await
    {
        Ok(r) if r.status().is_success() => {
            resp.ok = true;
            log::info!("wol sent via shell-dock for {mac}");
        }
        Ok(r) => {
            let status = r.status();
            let text = r.text().await.unwrap_or_default();
            resp.ok = false;
            resp.error = format!("shell-dock {status}: {}", text.chars().take(200).collect::<String>());
        }
        Err(e) => {
            resp.ok = false;
            resp.error = format!("call shell-dock failed: {e}");
        }
    }
    resp
}