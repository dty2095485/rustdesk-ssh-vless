#[cfg(not(target_os = "ios"))]
use hbb_common::whoami;
use hbb_common::{
    allow_err,
    anyhow::bail,
    config::Config,
    config::{self, RENDEZVOUS_PORT},
    log,
    protobuf::Message as _,
    rendezvous_proto::*,
    tokio::{
        self,
        sync::mpsc::{unbounded_channel, UnboundedReceiver, UnboundedSender},
    },
    ResultType,
};

use std::{
    collections::{HashMap, HashSet},
    net::{IpAddr, Ipv4Addr, SocketAddr, ToSocketAddrs, UdpSocket},
    time::Instant,
};

type Message = RendezvousMessage;

#[cfg(not(target_os = "ios"))]
pub(super) fn start_listening() -> ResultType<()> {
    let addr = SocketAddr::from(([0, 0, 0, 0], get_broadcast_port()));
    let socket = std::net::UdpSocket::bind(addr)?;
    socket.set_read_timeout(Some(std::time::Duration::from_millis(1000)))?;
    log::info!("lan discovery listener started");
    loop {
        let mut buf = [0; 2048];
        if let Ok((len, addr)) = socket.recv_from(&mut buf) {
            if let Ok(msg_in) = Message::parse_from_bytes(&buf[0..len]) {
                match msg_in.union {
                    Some(rendezvous_message::Union::PeerDiscovery(p)) => {
                        if p.cmd == "ping"
                            && config::option2bool(
                                "enable-lan-discovery",
                                &Config::get_option("enable-lan-discovery"),
                            )
                        {
                            let id = Config::get_id();
                            if p.id == id {
                                continue;
                            }
                            if let Some(self_addr) = get_ipaddr_by_peer(&addr) {
                                let mut msg_out = Message::new();
                                let mut hostname = crate::whoami_hostname();
                                // The default hostname is "localhost" which is a bit confusing
                                if hostname == "localhost" {
                                    hostname = "unknown".to_owned();
                                }
                                let peer = PeerDiscovery {
                                    cmd: "pong".to_owned(),
                                    mac: get_mac(&self_addr),
                                    id,
                                    hostname,
                                    username: crate::platform::get_active_username(),
                                    platform: whoami::platform().to_string(),
                                    ..Default::default()
                                };
                                msg_out.set_peer_discovery(peer);
                                socket.send_to(&msg_out.write_to_bytes()?, addr).ok();
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
    }
}

#[tokio::main(flavor = "current_thread")]
pub async fn discover() -> ResultType<()> {
    let sockets = send_query()?;
    let rx = spawn_wait_responses(sockets);
    handle_received_peers(rx).await?;

    log::info!("discover ping done");
    Ok(())
}

pub fn send_wol(id: String) {
    let interfaces = default_net::get_interfaces();
    for peer in &config::LanPeers::load().peers {
        if peer.id == id {
            for (_, mac) in peer.ip_mac.iter() {
                if let Ok(mac_addr) = mac.parse() {
                    for interface in &interfaces {
                        for ipv4 in &interface.ipv4 {
                            // remove below mask check to avoid unexpected bug
                            // if (u32::from(ipv4.addr) & u32::from(ipv4.netmask)) == (u32::from(peer_ip) & u32::from(ipv4.netmask))
                            log::info!("Send wol to {mac_addr} of {}", ipv4.addr);
                            allow_err!(wol::send_wol(mac_addr, None, Some(IpAddr::V4(ipv4.addr))));
                        }
                    }
                }
            }
            break;
        }
    }
}

// 本机物理网卡 MAC 列表，逗号分隔，默认路由网卡排第一。
// 随 RegisterPk 上报给 hbbs，供其他客户端远程唤醒时按 ID 查询。
pub fn get_local_macs() -> String {
    #[cfg(not(target_os = "ios"))]
    {
        let mut macs: Vec<String> = Vec::new();
        // 默认路由网卡的 MAC 优先（UDP connect 不实际发包，仅查路由）。
        if let Some(ip) = get_ipaddr_by_peer("8.8.8.8:53") {
            if let Ok(mac) = get_mac_by_ip(&ip) {
                macs.push(mac.to_lowercase());
            }
        }
        for interface in default_net::get_interfaces() {
            // 跳过无 IP 的接口（多为虚拟/未启用网卡）。
            if interface.ipv4.is_empty() && interface.ipv6.is_empty() {
                continue;
            }
            if let Some(mac) = interface.mac_addr {
                let m = mac.address().to_lowercase();
                if !m.is_empty() && m != "00:00:00:00:00:00" && !macs.contains(&m) {
                    macs.push(m);
                }
            }
        }
        macs.join(",")
    }
    #[cfg(target_os = "ios")]
    {
        String::new()
    }
}

// 经 hbbs 远程唤醒：hbbs 再带内网令牌调同机 shell-dock，由局域网路由器发魔术包。
// 用于控制端与目标不在同一局域网、或目标离线无法本地广播的场景。
pub async fn send_wol_via_server(id: &str) -> ResultType<()> {
    // 优先带局域网发现缓存的 MAC；没有也可只传 ID，由服务端按注册上报解析。
    let mut mac = String::new();
    for peer in &config::LanPeers::load().peers {
        if peer.id == id {
            if let Some((_, m)) = peer.ip_mac.iter().next() {
                mac = m.clone();
            }
            break;
        }
    }
    let (server, _servers, _contained) = crate::get_rendezvous_server(3000).await;
    let mut socket = hbb_common::socket_client::connect_tcp(server, 5000).await?;
    let key = crate::get_key(true).await;
    let mut msg_out = Message::new();
    msg_out.set_wol_request(WolRequest {
        mac,
        key,
        id: id.to_owned(),
        ..Default::default()
    });
    socket.send(&msg_out).await?;
    if let Some(msg_in) = crate::get_next_nonkeyexchange_msg(&mut socket, Some(20000)).await {
        if let Some(rendezvous_message::Union::WolResponse(resp)) = msg_in.union {
            if resp.ok {
                return Ok(());
            }
            bail!("{}", resp.error);
        }
    }
    bail!("no wol response from server");
}

#[inline]
fn get_broadcast_port() -> u16 {
    (RENDEZVOUS_PORT + 3) as _
}

fn get_mac(_ip: &IpAddr) -> String {
    #[cfg(not(target_os = "ios"))]
    if let Ok(mac) = get_mac_by_ip(_ip) {
        mac.to_string()
    } else {
        "".to_owned()
    }
    #[cfg(target_os = "ios")]
    "".to_owned()
}

#[cfg(not(target_os = "ios"))]
fn get_mac_by_ip(ip: &IpAddr) -> ResultType<String> {
    for interface in default_net::get_interfaces() {
        match ip {
            IpAddr::V4(local_ipv4) => {
                if interface.ipv4.iter().any(|x| x.addr == *local_ipv4) {
                    if let Some(mac_addr) = interface.mac_addr {
                        return Ok(mac_addr.address());
                    }
                }
            }
            IpAddr::V6(local_ipv6) => {
                if interface.ipv6.iter().any(|x| x.addr == *local_ipv6) {
                    if let Some(mac_addr) = interface.mac_addr {
                        return Ok(mac_addr.address());
                    }
                }
            }
        }
    }
    bail!("No interface found for ip: {:?}", ip);
}

// Mainly from https://github.com/shellrow/default-net/blob/cf7ca24e7e6e8e566ed32346c9cfddab3f47e2d6/src/interface/shared.rs#L4
fn get_ipaddr_by_peer<A: ToSocketAddrs>(peer: A) -> Option<IpAddr> {
    let socket = match UdpSocket::bind("0.0.0.0:0") {
        Ok(s) => s,
        Err(_) => return None,
    };

    match socket.connect(peer) {
        Ok(()) => (),
        Err(_) => return None,
    };

    match socket.local_addr() {
        Ok(addr) => return Some(addr.ip()),
        Err(_) => return None,
    };
}

fn create_broadcast_sockets() -> Vec<UdpSocket> {
    let mut ipv4s = Vec::new();
    // TODO: maybe we should use a better way to get ipv4 addresses.
    // But currently, it's ok to use `[Ipv4Addr::UNSPECIFIED]` for discovery.
    // `default_net::get_interfaces()` causes undefined symbols error when `flutter build` on iOS simulator x86_64
    #[cfg(not(any(target_os = "ios")))]
    for interface in default_net::get_interfaces() {
        for ipv4 in &interface.ipv4 {
            ipv4s.push(ipv4.addr.clone());
        }
    }
    ipv4s.push(Ipv4Addr::UNSPECIFIED); // for robustness
    let mut sockets = Vec::new();
    for v4_addr in ipv4s {
        // removing v4_addr.is_private() check, https://github.com/rustdesk/rustdesk/issues/4663
        if let Ok(s) = UdpSocket::bind(SocketAddr::from((v4_addr, 0))) {
            if s.set_broadcast(true).is_ok() {
                sockets.push(s);
            }
        }
    }
    sockets
}

fn send_query() -> ResultType<Vec<UdpSocket>> {
    let sockets = create_broadcast_sockets();
    if sockets.is_empty() {
        bail!("Found no bindable ipv4 addresses");
    }

    let mut msg_out = Message::new();
    // We may not be able to get the mac address on mobile platforms.
    // So we need to use the id to avoid discovering ourselves.
    #[cfg(any(target_os = "android", target_os = "ios"))]
    let id = crate::ui_interface::get_id();
    // `crate::ui_interface::get_id()` will cause error:
    // `get_id()` uses async code with `current_thread`, which is not allowed in this context.
    //
    // No need to get id for desktop platforms.
    // We can use the mac address to identify the device.
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    let id = "".to_owned();
    let peer = PeerDiscovery {
        cmd: "ping".to_owned(),
        id,
        ..Default::default()
    };
    msg_out.set_peer_discovery(peer);
    let out = msg_out.write_to_bytes()?;
    let maddr = SocketAddr::from(([255, 255, 255, 255], get_broadcast_port()));
    for socket in &sockets {
        allow_err!(socket.send_to(&out, maddr));
    }
    log::info!("discover ping sent");
    Ok(sockets)
}

fn wait_response(
    socket: UdpSocket,
    timeout: Option<std::time::Duration>,
    tx: UnboundedSender<config::DiscoveryPeer>,
) -> ResultType<()> {
    let mut last_recv_time = Instant::now();

    let local_addr = socket.local_addr();
    let try_get_ip_by_peer = match local_addr.as_ref() {
        Err(..) => true,
        Ok(addr) => addr.ip().is_unspecified(),
    };
    let mut mac: Option<String> = None;

    socket.set_read_timeout(timeout)?;
    loop {
        let mut buf = [0; 2048];
        if let Ok((len, addr)) = socket.recv_from(&mut buf) {
            if let Ok(msg_in) = Message::parse_from_bytes(&buf[0..len]) {
                match msg_in.union {
                    Some(rendezvous_message::Union::PeerDiscovery(p)) => {
                        last_recv_time = Instant::now();
                        if p.cmd == "pong" {
                            if !crate::common::is_valid_untrusted_peer_id(&p.id) {
                                log::warn!(
                                    "Ignoring LAN discovery response from {} with invalid peer id",
                                    addr
                                );
                                continue;
                            }

                            let local_mac = if try_get_ip_by_peer {
                                if let Some(self_addr) = get_ipaddr_by_peer(&addr) {
                                    get_mac(&self_addr)
                                } else {
                                    "".to_owned()
                                }
                            } else {
                                match mac.as_ref() {
                                    Some(m) => m.clone(),
                                    None => {
                                        let m = if let Ok(local_addr) = local_addr {
                                            get_mac(&local_addr.ip())
                                        } else {
                                            "".to_owned()
                                        };
                                        mac = Some(m.clone());
                                        m
                                    }
                                }
                            };

                            if local_mac.is_empty() && p.mac.is_empty() || local_mac != p.mac {
                                allow_err!(tx.send(config::DiscoveryPeer {
                                    id: p.id.clone(),
                                    ip_mac: HashMap::from([
                                        (addr.ip().to_string(), p.mac.clone(),)
                                    ]),
                                    username: p.username.clone(),
                                    hostname: p.hostname.clone(),
                                    platform: p.platform.clone(),
                                    online: true,
                                }));
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
        if last_recv_time.elapsed().as_millis() > 3_000 {
            break;
        }
    }
    Ok(())
}

fn spawn_wait_responses(sockets: Vec<UdpSocket>) -> UnboundedReceiver<config::DiscoveryPeer> {
    let (tx, rx) = unbounded_channel::<_>();
    for socket in sockets {
        let tx_clone = tx.clone();
        std::thread::spawn(move || {
            allow_err!(wait_response(
                socket,
                Some(std::time::Duration::from_millis(10)),
                tx_clone
            ));
        });
    }
    rx
}

async fn handle_received_peers(mut rx: UnboundedReceiver<config::DiscoveryPeer>) -> ResultType<()> {
    let mut peers = config::LanPeers::load().peers;
    peers.iter_mut().for_each(|peer| {
        peer.online = false;
    });

    let mut response_set = HashSet::new();
    let mut last_write_time: Option<Instant> = None;
    loop {
        tokio::select! {
            data = rx.recv() => match data {
                Some(mut peer) => {
                    let in_response_set = !response_set.insert(peer.id.clone());
                    if let Some(pos) = peers.iter().position(|x| x.is_same_peer(&peer) ) {
                        let peer1 = peers.remove(pos);
                        if in_response_set {
                            peer.ip_mac.extend(peer1.ip_mac);
                            peer.online = true;
                        }
                    }
                    peers.insert(0, peer);
                    if last_write_time.map(|t| t.elapsed().as_millis() > 300).unwrap_or(true)  {
                        config::LanPeers::store(&peers);
                        #[cfg(feature = "flutter")]
                        crate::flutter_ffi::main_load_lan_peers();
                        last_write_time = Some(Instant::now());
                    }
                }
                None => {
                    break
                }
            }
        }
    }

    config::LanPeers::store(&peers);
    #[cfg(feature = "flutter")]
    crate::flutter_ffi::main_load_lan_peers();
    Ok(())
}

// 客户端自报公网 IPv4：hbbs 收到的 TCP 源地址在 VLESS/反代场景下是 127.0.0.1，
// 必须客户端主动查一次上报给 hbbs，供远程唤醒做站点归属匹配。
// 带 10 分钟缓存：注册每 15 秒一次，不能每次同步外查（最坏阻塞注册循环 16 秒）。
// 缓存过期时先返回旧值、后台异步刷新；首次无缓存返回空串并触发后台查询，
// 下次注册（15 秒后）即可带上。服务端对空串保留旧值，语义安全。
static PUBLIC_IP_CACHE: std::sync::Mutex<Option<(String, std::time::Instant)>> =
    std::sync::Mutex::new(None);
static PUBLIC_IP_FETCHING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
const PUBLIC_IP_TTL: std::time::Duration = std::time::Duration::from_secs(600);

pub async fn get_public_ip() -> String {
    let cached = PUBLIC_IP_CACHE.lock().unwrap().clone();
    let fresh = cached
        .as_ref()
        .map(|(_, at)| at.elapsed() < PUBLIC_IP_TTL)
        .unwrap_or(false);
    if !fresh
        && !PUBLIC_IP_FETCHING.swap(true, std::sync::atomic::Ordering::SeqCst)
    {
        // 后台刷新，不阻塞注册路径。
        hbb_common::tokio::spawn(async move {
            let ip = fetch_public_ip().await;
            if !ip.is_empty() {
                *PUBLIC_IP_CACHE.lock().unwrap() = Some((ip, std::time::Instant::now()));
            }
            PUBLIC_IP_FETCHING.store(false, std::sync::atomic::Ordering::SeqCst);
        });
    }
    cached.map(|(ip, _)| ip).unwrap_or_default()
}

// 从文本中提取首个合法公网 IPv4（兼容 ipip.net 的中文句子回显）。
fn extract_public_ipv4(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    let mut start = None;
    for i in 0..=bytes.len() {
        let is_ip_char = i < bytes.len() && (bytes[i].is_ascii_digit() || bytes[i] == b'.');
        if is_ip_char && start.is_none() {
            start = Some(i);
        } else if !is_ip_char {
            if let Some(s) = start {
                let cand = &text[s..i];
                let parts: Vec<&str> = cand.split('.').collect();
                if parts.len() == 4 && parts.iter().all(|p| p.parse::<u8>().is_ok()) {
                    let oct: Vec<u8> = parts.iter().map(|p| p.parse::<u8>().unwrap()).collect();
                    let private = oct[0] == 10
                        || oct[0] == 127
                        || oct[0] == 0
                        || (oct[0] == 192 && oct[1] == 168)
                        || (oct[0] == 172 && (16..=31).contains(&oct[1]))
                        || (oct[0] == 100 && (64..=127).contains(&oct[1]))
                        || (oct[0] == 169 && oct[1] == 254);
                    if !private {
                        return Some(cand.to_string());
                    }
                }
            }
            start = None;
        }
    }
    None
}

async fn fetch_public_ip() -> String {
    use hbb_common::tokio::time::timeout;
    use std::time::Duration;

    let client = match reqwest::Client::builder()
        .timeout(Duration::from_secs(4))
        .build()
    {
        Ok(c) => c,
        Err(_) => return String::new(),
    };
    // 前三个为纯文本回显；ipip.net 返回中文句子，由 extract_public_ipv4 提取。
    let endpoints = [
        "https://api4.ipify.org",
        "https://ipv4.icanhazip.com",
        "https://v4.ident.me",
        "https://myip.ipip.net",
    ];
    for url in endpoints {
        match timeout(Duration::from_secs(4), client.get(url).send()).await {
            Ok(Ok(resp)) => {
                if let Ok(text) = resp.text().await {
                    if let Some(ip) = extract_public_ipv4(&text) {
                        return ip;
                    }
                }
            }
            _ => continue,
        }
    }
    String::new()
}
