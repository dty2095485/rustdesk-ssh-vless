use crate::{
    bail,
    config::{Config, Socks5Server, VlessServer},
    sha2::{Digest, Sha256},
    tcp::FramedStream,
    ResultType,
};
use serde_json::{json, Value};
use std::{convert::TryFrom, time::Duration};
#[cfg(not(any(target_os = "android", target_os = "ios", target_os = "windows")))]
use std::{
    fs,
    process::{Child, Command, Stdio},
};
use tokio::{net::TcpListener, sync::Mutex, time::sleep};

const OPTION_PUBLIC_KEY: &str = "vless-reality-public-key";
const OPTION_SHORT_ID: &str = "vless-reality-short-id";
const OPTION_FINGERPRINT: &str = "vless-reality-fingerprint";
const OPTION_FLOW: &str = "vless-reality-flow";

crate::lazy_static::lazy_static! {
    static ref SIDECAR: Mutex<Option<RealitySidecar>> = Mutex::new(None);
}

// iOS, Windows and Android keep the Xray core inside the RustDesk process. iOS
// links libXray statically; Windows and Android load a c-shared library through
// the same C ABI at runtime. macOS and Linux still launch the bundled `xray`
// executable.
#[cfg(any(target_os = "android", target_os = "ios", target_os = "windows"))]
mod inprocess {
    use super::*;
    use std::ffi::{CStr, CString};
    use std::os::raw::c_char;
    use std::sync::OnceLock;

    type InvokeFn = unsafe extern "C" fn(*const c_char) -> *mut c_char;
    type FreeFn = unsafe extern "C" fn(*mut c_char);

    struct Api {
        invoke: InvokeFn,
        free: FreeFn,
        #[cfg(target_os = "windows")]
        _module: winapi::shared::minwindef::HMODULE,
        #[cfg(target_os = "android")]
        _handle: *mut std::os::raw::c_void,
    }

    // The handles live for the rest of the process, so sharing the function
    // pointers and the module base is safe.
    #[cfg(target_os = "windows")]
    unsafe impl Send for Api {}
    #[cfg(target_os = "windows")]
    unsafe impl Sync for Api {}
    #[cfg(target_os = "android")]
    unsafe impl Send for Api {}
    #[cfg(target_os = "android")]
    unsafe impl Sync for Api {}

    static API: OnceLock<Result<Api, String>> = OnceLock::new();

    fn api() -> ResultType<&'static Api> {
        match API.get_or_init(load_api) {
            Ok(api) => Ok(api),
            Err(err) => bail!("{err}"),
        }
    }

    fn invoke(request: &Value) -> ResultType<Value> {
        let api = api()?;
        let req = CString::new(request.to_string())?;
        let text = unsafe {
            let ptr = (api.invoke)(req.as_ptr());
            if ptr.is_null() {
                bail!("libXray returned a null response");
            }
            let text = CStr::from_ptr(ptr).to_string_lossy().into_owned();
            (api.free)(ptr);
            text
        };
        Ok(serde_json::from_str(&text)?)
    }

    pub fn run(config: &Value) -> ResultType<()> {
        let request = json!({
            "apiVersion": 3,
            "method": "runXray",
            "payload": { "xrayJson": config.to_string() }
        });
        let resp = invoke(&request)?;
        if resp["success"].as_bool() != Some(true) {
            bail!(
                "In-process Xray Reality core failed to start: {}",
                resp["error"]
            );
        }
        Ok(())
    }

    pub fn stop() {
        let request = json!({ "apiVersion": 3, "method": "stopXray" });
        match invoke(&request) {
            Ok(resp) if resp["success"].as_bool() == Some(true) => {}
            Ok(resp) => log::warn!("stopXray failed: {}", resp["error"]),
            Err(err) => log::warn!("stopXray failed: {err}"),
        }
    }

    #[cfg(target_os = "ios")]
    fn load_api() -> Result<Api, String> {
        extern "C" {
            fn CGoInvoke(request: *const c_char) -> *mut c_char;
            fn CGoFree(value: *mut c_char);
        }
        Ok(Api {
            invoke: CGoInvoke,
            free: CGoFree,
        })
    }

    #[cfg(target_os = "windows")]
    fn load_api() -> Result<Api, String> {
        use std::os::windows::ffi::OsStrExt;
        use winapi::um::libloaderapi::{GetProcAddress, LoadLibraryW};

        let current = std::env::current_exe()
            .map_err(|err| format!("RustDesk executable path is unavailable: {err}"))?;
        let parent = current
            .parent()
            .ok_or_else(|| "RustDesk executable directory is unavailable".to_owned())?;
        let path = parent.join("libXray.dll");
        if !path.is_file() {
            return Err(format!(
                "Bundled Xray Reality core is missing: {}",
                path.display()
            ));
        }
        let wide: Vec<u16> = path
            .as_os_str()
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
        unsafe {
            let module = LoadLibraryW(wide.as_ptr());
            if module.is_null() {
                return Err(format!(
                    "Failed to load the bundled Xray Reality core at {}: {}",
                    path.display(),
                    std::io::Error::last_os_error()
                ));
            }
            let invoke = GetProcAddress(module, b"CGoInvoke\0".as_ptr() as _);
            let free = GetProcAddress(module, b"CGoFree\0".as_ptr() as _);
            if invoke.is_null() || free.is_null() {
                winapi::um::libloaderapi::FreeLibrary(module);
                return Err(format!(
                    "Bundled Xray Reality core exports are missing: {}",
                    path.display()
                ));
            }
            Ok(Api {
                invoke: std::mem::transmute(invoke),
                free: std::mem::transmute(free),
                _module: module,
            })
        }
    }

    #[cfg(target_os = "android")]
    fn load_api() -> Result<Api, String> {
        use std::os::unix::ffi::OsStrExt;

        let directory = std::env::var("RUSTDESK_ANDROID_NATIVE_LIB_DIR")
            .map_err(|_| "Android native library directory is unavailable".to_owned())?;
        let path = std::path::PathBuf::from(directory).join("libxraycore.so");
        if !path.is_file() {
            return Err(format!(
                "Bundled Android Xray Reality core is missing: {}",
                path.display()
            ));
        }
        let path = CString::new(path.as_os_str().as_bytes())
            .map_err(|_| "Android native library path is invalid".to_owned())?;
        unsafe {
            let handle = libc::dlopen(path.as_ptr(), libc::RTLD_NOW | libc::RTLD_LOCAL);
            if handle.is_null() {
                let error = libc::dlerror();
                let detail = if error.is_null() {
                    "unknown dlopen error".to_owned()
                } else {
                    CStr::from_ptr(error).to_string_lossy().into_owned()
                };
                return Err(format!("Failed to load the Android Xray core: {detail}"));
            }
            let invoke = libc::dlsym(handle, b"CGoInvoke\0".as_ptr() as *const c_char);
            let free = libc::dlsym(handle, b"CGoFree\0".as_ptr() as *const c_char);
            if invoke.is_null() || free.is_null() {
                libc::dlclose(handle);
                return Err("Android Xray core exports are missing".to_owned());
            }
            Ok(Api {
                invoke: std::mem::transmute(invoke),
                free: std::mem::transmute(free),
                _handle: handle,
            })
        }
    }
}

struct RealitySettings {
    endpoint: String,
    port: u16,
    uuid: String,
    server_name: String,
    public_key: String,
    short_id: String,
    fingerprint: String,
    flow: String,
}

struct RealitySidecar {
    #[cfg(not(any(target_os = "android", target_os = "ios", target_os = "windows")))]
    child: Child,
    local_port: u16,
    signature: String,
}

impl RealitySidecar {
    fn is_alive(&mut self) -> ResultType<bool> {
        #[cfg(any(target_os = "android", target_os = "ios", target_os = "windows"))]
        return Ok(true);
        #[cfg(not(any(target_os = "android", target_os = "ios", target_os = "windows")))]
        return Ok(self.child.try_wait()?.is_none());
    }
}

impl Drop for RealitySidecar {
    fn drop(&mut self) {
        #[cfg(any(target_os = "android", target_os = "ios", target_os = "windows"))]
        inprocess::stop();
        #[cfg(not(any(target_os = "android", target_os = "ios", target_os = "windows")))]
        {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}

impl RealitySettings {
    fn from_config(config: &VlessServer) -> ResultType<Self> {
        let port = u16::try_from(config.port)
            .map_err(|_| anyhow::anyhow!("VLESS Reality port is invalid"))?;
        if config.server.is_empty() || config.uuid.is_empty() || config.server_name.is_empty() {
            bail!("VLESS Reality server, UUID and SNI are required");
        }
        uuid::Uuid::parse_str(&config.uuid)
            .map_err(|err| anyhow::anyhow!("VLESS Reality UUID is invalid: {err}"))?;
        let public_key = Config::get_option(OPTION_PUBLIC_KEY);
        let short_id = Config::get_option(OPTION_SHORT_ID);
        if public_key.is_empty() || short_id.is_empty() {
            bail!("VLESS Reality public key and short ID are required");
        }
        let fingerprint = match Config::get_option(OPTION_FINGERPRINT).as_str() {
            "" => "chrome".to_owned(),
            value => value.to_owned(),
        };
        let flow = match Config::get_option(OPTION_FLOW).as_str() {
            "" => "xtls-rprx-vision".to_owned(),
            "none" => String::new(),
            value => value.to_owned(),
        };
        Ok(Self {
            endpoint: config.server.clone(),
            port,
            uuid: config.uuid.clone(),
            server_name: config.server_name.clone(),
            public_key,
            short_id,
            fingerprint,
            flow,
        })
    }

    fn signature(&self) -> String {
        let source = format!(
            "{}:{}:{}:{}:{}:{}:{}:{}",
            self.endpoint,
            self.port,
            self.uuid,
            self.server_name,
            self.public_key,
            self.short_id,
            self.fingerprint,
            self.flow
        );
        format!("{:x}", Sha256::digest(source.as_bytes()))
    }
}

pub async fn connect(
    target: &str,
    config: &VlessServer,
    ms_timeout: u64,
) -> ResultType<FramedStream> {
    let settings = RealitySettings::from_config(config)?;
    let local_port = ensure_sidecar(&settings, ms_timeout).await?;
    let target = restricted_target(target)?;
    let proxy = Socks5Server {
        proxy: format!("127.0.0.1:{local_port}"),
        username: String::new(),
        password: String::new(),
    };
    FramedStream::connect(target.as_str(), None, &proxy, ms_timeout).await
}

fn restricted_target(target: &str) -> ResultType<String> {
    let port = if let Ok(address) = target.parse::<std::net::SocketAddr>() {
        address.port()
    } else {
        target
            .rsplit_once(':')
            .ok_or_else(|| anyhow::anyhow!("VLESS Reality target must include a port"))?
            .1
            .parse::<u16>()?
    };
    // The REALITY credential is checked by Xray before this destination is
    // opened. Route it to the same authenticated-only loopback listeners used
    // by hbvless/hbssh, never to the public RustDesk listeners.
    let port = match port {
        21115 => 22115,
        21116 => 22116,
        21117 | 443 | 8443 => 22117,
        _ => bail!("VLESS Reality destination port is not permitted"),
    };
    Ok(format!("127.0.0.1:{port}"))
}

async fn ensure_sidecar(settings: &RealitySettings, ms_timeout: u64) -> ResultType<u16> {
    let signature = settings.signature();
    let mut sidecar = SIDECAR.lock().await;
    if let Some(current) = sidecar.as_mut() {
        if current.signature == signature && current.is_alive()? {
            return Ok(current.local_port);
        }
    }
    sidecar.take();

    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let local_port = listener.local_addr()?.port();
    drop(listener);

    #[cfg(any(target_os = "android", target_os = "ios", target_os = "windows"))]
    {
        let config = build_sidecar_config(settings, local_port);
        inprocess::run(&config)?;
        let wait_limit = Duration::from_millis(ms_timeout.clamp(1_000, 10_000));
        let started = std::time::Instant::now();
        loop {
            if tokio::net::TcpStream::connect(("127.0.0.1", local_port))
                .await
                .is_ok()
            {
                break;
            }
            if started.elapsed() >= wait_limit {
                inprocess::stop();
                bail!("Timed out starting the in-process Xray Reality core");
            }
            sleep(Duration::from_millis(50)).await;
        }
        *sidecar = Some(RealitySidecar {
            local_port,
            signature,
        });
        return Ok(local_port);
    }

    #[cfg(not(any(target_os = "android", target_os = "ios", target_os = "windows")))]
    {
        let executable = sidecar_executable()?;
        let config_path = write_sidecar_config(settings, local_port)?;
        let mut command = Command::new(&executable);
        command
            .arg("run")
            .arg("-c")
            .arg(&config_path)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        if let Some(parent) = executable.parent() {
            command.current_dir(parent);
        }
        let mut child = command.spawn().map_err(|err| {
            anyhow::anyhow!(
                "Failed to start the bundled Xray Reality core at {}: {err}",
                executable.display()
            )
        })?;

        let wait_limit = Duration::from_millis(ms_timeout.clamp(1_000, 10_000));
        let started = std::time::Instant::now();
        loop {
            if tokio::net::TcpStream::connect(("127.0.0.1", local_port))
                .await
                .is_ok()
            {
                break;
            }
            if let Some(status) = child.try_wait()? {
                bail!("Bundled Xray Reality core exited during startup: {status}");
            }
            if started.elapsed() >= wait_limit {
                let _ = child.kill();
                let _ = child.wait();
                bail!("Timed out starting the bundled Xray Reality core");
            }
            sleep(Duration::from_millis(50)).await;
        }

        *sidecar = Some(RealitySidecar {
            child,
            local_port,
            signature,
        });
        Ok(local_port)
    }
}

#[cfg(not(any(target_os = "android", target_os = "ios", target_os = "windows")))]
fn sidecar_executable() -> ResultType<std::path::PathBuf> {
    let current = std::env::current_exe()?;
    let parent = current
        .parent()
        .ok_or_else(|| anyhow::anyhow!("RustDesk executable directory is unavailable"))?;
    let executable = parent.join("xray");
    if !executable.is_file() {
        bail!(
            "Bundled Xray Reality core is missing: {}",
            executable.display()
        );
    }
    Ok(executable)
}

#[cfg(not(any(target_os = "android", target_os = "ios", target_os = "windows")))]
fn write_sidecar_config(
    settings: &RealitySettings,
    local_port: u16,
) -> ResultType<std::path::PathBuf> {
    let config = build_sidecar_config(settings, local_port);
    let directory = std::env::temp_dir().join(format!("rustdesk-reality-{}", std::process::id()));
    fs::create_dir_all(&directory)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&directory, fs::Permissions::from_mode(0o700))?;
    }
    let path = directory.join("config.json");
    fs::write(&path, serde_json::to_vec_pretty(&config)?)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600))?;
    }
    Ok(path)
}

fn build_sidecar_config(settings: &RealitySettings, local_port: u16) -> Value {
    json!({
        "log": { "loglevel": "warning" },
        "inbounds": [{
            "tag": "rustdesk-local",
            "listen": "127.0.0.1",
            "port": local_port,
            "protocol": "socks",
            "settings": { "auth": "noauth", "udp": false },
            "sniffing": { "enabled": false }
        }],
        "outbounds": [{
            "tag": "rustdesk-reality",
            "protocol": "vless",
            "settings": {
                "vnext": [{
                    "address": settings.endpoint,
                    "port": settings.port,
                    "users": [{
                        "id": settings.uuid,
                        "encryption": "none",
                        "flow": settings.flow
                    }]
                }]
            },
            "streamSettings": {
                "network": "raw",
                "security": "reality",
                "realitySettings": {
                    "show": false,
                    "fingerprint": settings.fingerprint,
                    "serverName": settings.server_name,
                    "password": settings.public_key,
                    "shortId": settings.short_id,
                    "spiderX": "/"
                }
            }
        }],
        "routing": {
            "domainStrategy": "AsIs",
            "rules": [{
                "type": "field",
                "inboundTag": ["rustdesk-local"],
                "outboundTag": "rustdesk-reality"
            }]
        }
    })
}

#[cfg(test)]
mod tests {
    use super::{build_sidecar_config, restricted_target, RealitySettings};

    #[test]
    fn reality_targets_are_loopback_only() {
        assert_eq!(
            restricted_target("server.example:21116").unwrap(),
            "127.0.0.1:22116"
        );
        assert_eq!(
            restricted_target("server.example:443").unwrap(),
            "127.0.0.1:22117"
        );
        assert!(restricted_target("server.example:22").is_err());
    }

    #[test]
    fn reality_config_uses_current_xray_fields() {
        let settings = RealitySettings {
            endpoint: "rd.example.com".to_owned(),
            port: 443,
            uuid: "11111111-1111-4111-8111-111111111111".to_owned(),
            server_name: "rd.example.com".to_owned(),
            public_key: "public-key".to_owned(),
            short_id: "0123456789abcdef".to_owned(),
            fingerprint: "chrome".to_owned(),
            flow: String::new(),
        };
        let config = build_sidecar_config(&settings, 10808);
        let user = &config["outbounds"][0]["settings"]["vnext"][0]["users"][0];
        let reality = &config["outbounds"][0]["streamSettings"]["realitySettings"];
        assert_eq!(user["flow"], "");
        assert_eq!(reality["password"], "public-key");
        assert_eq!(reality["shortId"], "0123456789abcdef");
        assert_eq!(reality["serverName"], "rd.example.com");
    }
}
