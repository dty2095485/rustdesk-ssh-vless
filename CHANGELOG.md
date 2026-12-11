# Changelog

All notable changes to this fork are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project keeps
one section per published build.

Version numbers are the upstream version plus a fork revision (`1.5.1.2` means
upstream RustDesk `1.5.1`, fork revision `2`), so they are deliberately not
semantic versions. Upstream tags (`1.5.0`, `1.5.1`) live in the source mirror,
fork releases are tagged `v<version>` in this repository.

> **WOL is opt-in.** The remote wake-on-LAN feature is disabled by default
> (`allow-wol` option, off unless explicitly enabled in Settings). With the
> option off the client does not report its MACs, shows no WOL menu and sends
> no wake requests. The server-side proxy requires a self-hosted ShellDock
> deployment and an `INTERNAL_WOL_TOKEN`; no private addresses, credentials or
> topology are embedded in the source or installers.

## [1.5.5.6] - 2026-12-11

### Changed

- Auto-update and WOL service parameters are no longer compiled into the
  client. They are configured in Settings → Network → Service and update;
  defaults are empty and both features are disabled until configured.
- Network profile JSON v5 adds `update` and `wol`; v4 imports still work.
- SSH private key and WOL token are not exported by default. The export dialog
  has an explicit opt-in for secrets.
- WOL can use a configured relay URL/token first, then fall back to hbbs and
  local broadcast.

## [1.5.5.5] - 2026-12-09

### Fixed

- Elevated update/install paths now stop the old tray before replacing files;
  startup cleanup remains as a fallback.
- Deployment/CLI paths reject an empty API server instead of building relative
  `/api/...` URLs.
- Removed the temporary always-on clipboard `OutputDebugStringA` tracing.
- Mobile update card uses the fork release URL instead of `rustdesk.com`.
- `/version/latest` selects the latest release with an asset for the client
  platform; Windows and Android both get 1.5.5.5, while macOS/Linux are not
  offered a build that does not exist.

## [1.5.5.4] - 2026-12-09

### Fixed

- **Update card changelog link used the upstream repository.** The link was
  hard-coded to `github.com/rustdesk/rustdesk/releases/tag/<version>`; it now
  uses the release URL returned by this fork's update endpoint.
- Includes the 1.5.5.3 Windows stale-tray fix.
- Windows-only release; Android remains on 1.5.5.2.

## [1.5.5.3] - 2026-12-09

### Fixed

- **Windows overwrite installs left the previous tray process running.** That
  process held the per-session tray mutex, so the new build could not start a
  tray; closing the new window then exited the UI with no tray icon. Windows
  startup now stops a stale tray for the same app and session before starting
  the current version's tray.
- This is a Windows-only release; Android remains on 1.5.5.2.

## [1.5.5.2] - 2026-12-09

### Fixed

- **Blank Windows installer and main window**: the previous build paired the
  new Rust core with a stale Flutter UI cache. `build_windows.ps1` and
  `build_apk.ps1` now run `flutter clean` before compiling the UI.
- **Installer page not appearing**: re-verified after the clean build.
- Removed the broken `1.5.5.1` release and tag.

### Changed

- Update checks use the official two-stage scheme: the ShellDock
  `/version/latest` endpoint returns a GitHub Release tag URL, then the client
  downloads and verifies the signed `rustdesk-update.json` from GitHub.
- The client only accepts releases from `dty2095485/rustdesk-ssh-vless` and
  supports four-part fork versions.
- Release documentation is split into English (`docs/releases/1.5.5.2.md`) and
  Chinese (`docs/releases/1.5.5.2.zh-CN.md`); the GitHub release body stays
  English with a link to the Chinese notes.

## [1.5.3.5] - 2026-12-06

### Changed

- **Windows and Android run the Xray core in-process**: REALITY no longer
  launches a separate `xray.exe` or executable `libxray.so`. Windows loads the
  official libXray `libXray.dll` (v26.11.9, `CGoInvoke`) with `LoadLibraryW`;
  Android loads a c-shared `libxraycore.so` built from the same libXray source
  with the NDK (`scripts/build/build_libxray_android.sh`) via `dlopen`.
  iOS/macOS keep their existing static `libXray.a` link; macOS and Linux still
  use the bundled `xray` executable. Packaging moves from `xray.exe` to
  `libXray.dll`, and the Windows Job-object / Android `PR_SET_PDEATHSIG`
  child-process plumbing is removed for those platforms.
- **WOL is now opt-in (`allow-wol`, default off)**: new Settings toggle on
  desktop and mobile ("Enable remote wake-on-LAN"). With the option off the
  client sends no wake requests (Flutter and legacy UI entry points gated),
  shows no WOL menu on peer cards, and reports an empty MAC list on
  registration. Toggling the option restarts the rendezvous mediator so the
  registration reflects the new state immediately. Same pattern as the VLESS
  parameters: reference defaults in code, real deployment configured by the
  user in the UI.
- iOS never shows the WOL menu and never reports MACs (compile-time guard
  unchanged).

### Security

- Sanitized release notes: removed a real public egress IP and private LAN
  gateway/device identifiers from the 1.5.3.3 notes and changelog.

## [1.5.3.4] - 2026-12-03

Windows client on upstream RustDesk **1.5.3**. Removes client-side public-IP
beaconing: the server now detects the real client IP at the access layer via
PROXY protocol, so the client no longer queries any external IP-echo service.

### Changed

- **Server-side real client IP detection**: the VPS access chain (nginx 443
  SNI mux → xray REALITY inbound → freedom outbound → hbbs VLESS internal
  listener) now passes the real client source IP end-to-end with PROXY
  protocol v1. hbbs peeks the `PROXY ` prefix on the loopback-only VLESS
  listener and uses the carried source address as the peer IP.
- **Client public-IP lookup removed**: `lan::get_public_ip` and the
  `RegisterPk.public_ip` reporting on registration are gone. The proto field
  is kept for compatibility with older servers; old clients that still report
  it are used as a fallback only when the access-layer IP is loopback.
- WOL site selection on hbbs prefers the access-layer detected IP over the
  legacy client-reported `public_ip`.

### Carried over

- Remote wake-on-LAN via hbbs + ShellDock tunnel (1.5.3.2) and MAC reporting
  on register (`RegisterPk.macs`, field 6) unchanged.

## [1.5.3.3] - 2026-12-03

Windows client on upstream RustDesk **1.5.3**. Fixes multi-site WOL routing:
the wake packet must be sent by the router at the *target's* site, and the only
reliable site discriminator is the public egress IP (inter-site CGNAT and
private LAN overlap make ARP/gateway unusable).

### Fixed

- Public-IP reporting for correct site selection: new `RegisterPk.public_ip`
  (field 7, both protos). Clients query their public IPv4 from well-known echo
  endpoints on registration (`lan::get_public_ip`, 4-endpoint fallback with a
  short timeout) and report it; hbbs persists it in `PeerInfo.public_ip`
  (serde-default, old rows/clients unaffected). On a WOL request hbbs now sends
  the target's reported public IP to ShellDock (falling back to the TCP source
  address only when no public IP is known), which matches it against each
  router's WAN egress IP to pick the correct sender.
  - Why this matters: the two CPE routers share a public IP in some
    deployments and both use the same private LAN gateway address, so neither
    public-IP-only nor ARP/DHCP matching works reliably alone; a
    client-reported public IP is the discriminator that does.
  - Verified: ShellDock picked the router whose WAN egress IP matched the
    target's reported IP, and the wake packet was delivered.

## [1.5.3.2] - 2026-12-03

Windows client on upstream RustDesk **1.5.3**; server-side WOL proxy deployed
to the production hbbs (musl static build via WSL, compose read-only mount).

### Added

- Remote wake-on-LAN via server (no LAN broadcast needed): new `WolRequest`/`WolResponse`
  rendezvous messages (fields 40/41 in both protos). `hbbs` handles `WolRequest`
  (`server/src/wol.rs`): validates key + MAC, then calls the co-located ShellDock
  internal endpoint `POST /api/internal/wol` with `INTERNAL_WOL_TOKEN`
  (URL overridable via `WOL_PROXY_URL`); ShellDock runs `etherwake` on the LAN
  router through its existing outbound SSH tunnel. Client `main_wol` now tries
  the server path first (`lan::send_wol_via_server`, MAC from LAN discovery
  cache) and falls back to local UDP broadcast; WOL menu entry added to recent
  and favorite peer cards; `cn.rs` translation "远程唤醒". No public inbound
  port on the home network. Verified: `cargo check` hbbs + client lib (flutter),
  `dart analyze` peer_card; ShellDock endpoint live-tested (loopback+token OK,
  public without token 403).
- MAC reporting for ID-based wake: `RegisterPk.macs` (field 6, both protos) —
  clients report their physical NIC MACs (default-route NIC first,
  `lan::get_local_macs`) on every registration; hbbs persists them in
  `PeerInfo.macs` (serde-default, old rows/clients unaffected) and marks
  registrations changed when MACs change. `WolRequest.id` (field 4): when `mac`
  is empty the server resolves the target's reported MAC by RustDesk ID, so any
  client can wake a registered peer without prior LAN discovery. Old clients
  without reported MACs get a clear error. hbbs musl build via WSL
  (`x86_64-unknown-linux-musl`, static, matches Alpine runtime container).

## [1.5.3.1] - 2026-11-13

Windows installer and Android APK on upstream RustDesk **1.5.3** (`95cca3f`, hbb_common `fae47e0`
unchanged) through the new patch series (`scripts/upstream/`); the Android
package was built on 2026-11-29 from the same tag.

### Added

- Upstream 1.5.1 → 1.5.3: request approval, trusted devices for direct-IP
  connections, greetd Wayland login screen over DRM.

### Fixed

- Upstream 1.5.1 → 1.5.3: Windows main-IPC authorization, installer directory
  guards and the named-pipe installer handoff that F-Secure blocked, service
  IPC retry before terminating the GUI, clipboard owner marker order, still
  screens no longer re-encoded on DRM, port-forward KCP handle lifetime, relay
  only to offered addresses, sensitive options blocked in strategy updates.

### Changed

- The client source is now the upstream tag plus a linear patch series (one
  commit per fork feature) instead of a hand-merged tree. Formatting-only and
  file-mode differences the old tree carried in ~50 upstream files were dropped,
  so these files are byte-identical to upstream again.

### Notes

- Upstream moved its `1.5.1` tag after release (`e1ca097` → `23e5bb4`); 1.5.1.x
  was built on `e1ca097`. 1.5.3 contains both.
- Windows x64 installer plus the Android arm64-v8a APK (`versionCode` 14073);
  neither was tested on a real device before release (see
  `docs/releases/1.5.3.1.md`). Docker unchanged.

## [1.5.1.5] - 2026-11-09

Windows installer plus the combined server image archive.

### Added

- The status line now reports the server-side view of this device
  (`服务端已确认` / `服务端未确认` next to `Ready (VLESS)`), refreshed every 10 s
  with the same `OnlineRequest` the address book uses. A local "Ready" could
  previously hide the case where hbbs had no fresh registration and every other
  client showed the device offline.
- hbbs accepts the change-id request the client sends (a `RegisterPk` with an
  empty `pk` and an `old_id`). Official hbbs answers `NOT_SUPPORT`, which the
  client surfaced as "server does not support", so changing an id to a custom
  one was impossible on a self-hosted server.

### Notes

- Renaming requires the old id's machine uuid, keeps `created_at`/`pk`, and is
  idempotent on retry; normal registration paths are unchanged.
- Known limits: `uuid` is the only credential for a rename, the path has no
  separate rate limit, and the previous id is not kept, so peers that still
  list it keep showing it offline.

## [1.5.1.4] - 2026-10-30

Windows-only release that completes the upstream packaging switch from 1.5.1.3.

### Fixed

- The published repository was missing 118 binary assets that `client/.gitignore`
  excludes (53 SVGs under `flutter/assets` plus icons and screenshots); the
  1.5.1.3 bundle shipped 21 of 75 assets. All of them are imported now and the
  payload matches 1.5.1.2 file for file (94 files, 75 bundle assets).

### Notes

- `1.5.1.3` is withdrawn: its Windows payload was incomplete. The GitHub
  release was removed, the tag and the local archive stay as a record.
- Installer still built with the upstream `libs/portable` packer, icon and
  manifest resources included; Android and Docker unchanged from 1.5.1.2.
## [1.5.1.3] - 2026-10-30 [withdrawn]

Windows-only build: the installer is now packaged exactly like upstream.

### Changed

- libs/portable self-extracting packer replaces the hand-written csc
  bootstrap, so the released EXE carries the RustDesk icon, a version resource
  and the manifest (previously the file showed a blank icon and no version).
- Fork patch: a plain double-click passes `--install` to the payload, keeping
  the previous install-the-service behaviour instead of only running the client.
- Build pipeline fixes required for a clean tag worktree: generate
  `src/ui/inline.rs`, run `flutter pub get` before the bridge codegen, use the
  upstream codegen invocation, keep C debug info (`-Z7`) opt-in because MSVC
  14.44 fails with D8050 on long build paths, and take the packer binary from the
  workspace target directory.

### Notes

- Windows x64 installer only; Android and Docker are unchanged from 1.5.1.2.
- The installer reports the upstream version (1.5.1) in its version resource, as
  the upstream assets do; the fork revision is in the file name and manifest.
## [1.5.1.2] - 2026-10-30

Rebuilt on top of the published 1.5.0.11 source, then merged with upstream
RustDesk 1.5.1.

### Added

- Upstream 1.5.1: configurable keyboard shortcuts, signed update-metadata
  verification, trusted-device V2 with legacy upgrade compatibility, address-book
  button for the web console, Android file transfer through SAF folders.
- Upstream 1.5.1: fixes across DRM/Wayland capture, macOS screen recording,
  Windows installer handoff and service control, WebSocket/WebRTC, clipboard and
  file transfer.

### Changed

- Source baseline is now the published 1.5.0.11 tree (previous 1.5.1.1 build had
  started from a local development tree that predated upstream 1.5.0).

### Fixed

- Windows clipboard file ownership no longer loses the upstream design that
  1.5.0.11 shipped: served file lists, `clipDataId` matching, 16 MiB range split
  and the 1 GiB frame cap are present again, next to the fork's dedicated
  high-throughput clipboard channel. 1.5.1.1 was missing them, which allowed
  another copy during a paste to splice the new file into the transfer and left
  large range requests unbounded.

### Notes

- Windows x64 installer, Android arm64-v8a APK (`versionCode` 12072), Docker
  amd64 archive.
- The Docker archive is the 1.5.1.1 image re-tagged for this version: the server
  binaries are unchanged.

## [1.5.1.1] - 2026-10-30 [superseded]

First merge onto upstream RustDesk 1.5.1 (Windows, Android, Docker).

### Known issues

- Windows clipboard file ownership regressed: the merge started from a stale
  local source tree, so upstream's 1.5.0 clipboard redesign (served file lists,
  `clipDataId`, 16 MiB split) was dropped while the fork's fast channel stayed.
  Superseded by 1.5.1.2; do not use for clipboard file transfers.

## [1.5.0.11] - 2026-10-15

### Fixed

- "No displays" after an RDP session over a RustDesk port forward: the service
  now retries the postponed session switch every 300 ms and performs it as soon
  as no port forward is active.
- Includes the 1.5.0.10 display-list fix.

## [1.5.0.10] - 2026-10-13

### Fixed

- Transient empty display lists during Windows session switches are no longer
  reported as "No Displays": the controlled side holds an empty list for two
  seconds, the controller keeps the current view for five seconds.
- Windows and Android packages in this release.

## [1.5.0.9] - 2026-10-10 [withdrawn]

Guarded internal-panel recovery candidate, withdrawn from testing after a report
of black screen and loss of access during shutdown/reinstallation. The exact
cause was not established. See `releases/1.5.0.9/WITHDRAWN.md` in the release
archive; do not use for unattended upgrades.

## [1.5.0.8] - 2026-10-10

### Fixed

- Pre-authentication recovery: a Windows controller's default desktop connection
  no longer requires authenticated `PeerInfo` before retrying a rendezvous
  failure that followed an observed reset.

## [1.5.0.7] - 2026-10-10

### Fixed

- Connection recovery after a Windows session transition: reset and rendezvous
  failure strings observed in that path are classified as recoverable, so the
  client negotiates again instead of staying offline.

## [1.5.0.6] - 2026-10-10

### Fixed

- The service loop no longer accepts the Windows unavailable-session sentinel in
  its early migration branch (the timed branch already rejected it), closing a
  close-before-invalid-launch path during RDP transitions.

## [1.5.0.2] - 2026-10-04

First package on upstream RustDesk 1.5.0.

### Added

- Windows x64 installer and Android arm64-v8a APK with VLESS TCP+TLS, VLESS
  REALITY, SSH tunnel and JSON network-profile import/export.
- Android configuration import through the system document picker.

### Changed

- Client protocol and platform code moved to `libs/base`; no server address, key
  or SSH credential is built into the packages.

### Fixed

- Android configuration import on API 32 and below after upstream removed
  `READ_EXTERNAL_STORAGE` from the manifest.

## [1.4.9] - 2026-08

Initial fork release on upstream RustDesk 1.4.9 (Windows x86_64), tagged
`v0.1.0` in this repository.

## Intermediate 1.5.0.x test builds

`1.5.0.1` (Android only) and `1.5.0.3` – `1.5.0.5` (Windows only) were
intermediate test builds of the 1.5.0 migration and the RDP session/display
investigation. No separate release notes were kept; per-build artifact records
are in the release archive manifests.
