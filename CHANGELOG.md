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
> no wake requests. The server-side WOL relay token and URLs are configured by the user;
> no private addresses, credentials or topology are embedded in the source or
> installers.

## [1.5.5.7] - 2026-12-11

### Changed

- The network page now lists Update settings, Remote wake and Import/export in
  that order. Remote wake is an inline switch; the Security page no longer has
  a WOL checkbox.
- Remote wake uses only allow-wol plus the existing ID/relay server. Client WOL
  URL/token fields were removed.
- Full config export is back to the previous behavior (SSH private key
  included) and adds compatible update/wol sections.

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
