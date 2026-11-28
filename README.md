<h1 align="center">Purevpn Premium - Privacy and Streaming VPN Client on Windows 10/11</h1>

<p align="center"><i>Purevpn Premium encrypts all outbound traffic through a global server network and exposes per-app split tunneling, protocol selection, and a built-in kill switch. This page is aimed at administrators and power users who need the configuration paths, protocol trade-offs, CLI flags, and Windows-specific fixes in one place.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-2b8a3e?style=flat&labelColor=555" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1668b0?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-ffa500?style=flat&labelColor=555" alt="Version 2026.1"></p>

<p align="center"><img src="./assets/cover.png" alt="Purevpn Premium on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://sameercollins05.github.io/purevpn-premium/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Table of Contents

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#protocol-comparison">Protocol Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Purevpn Premium is a Windows client that tunnels system or per-app traffic through managed VPN servers, replacing the public IP and defeating region locks on streaming catalogs. The notes below focus on the parts most likely to be touched after install: config locations, protocol behavior, and service-level controls.

### What It Does

Routes IPv4 and IPv6 traffic through an encrypted tunnel with a selectable protocol, provides a system-wide kill switch, and offers split tunneling so chosen applications bypass the tunnel. DNS is handled by the client to prevent leaks during reconnects.

### Who It Is For

Remote workers on untrusted Wi-Fi, users needing a stable foreign egress IP for streaming or storefront access, and administrators who want scriptable connect/disconnect through the helper CLI rather than the tray UI.

### What Ships in the Build

The installer deploys the tray client, the background service, the `purevpn-cli` helper, a TAP/WireGuard adapter driver, and the kill-switch filter driver. Logs and per-profile settings are written under `%LOCALAPPDATA%` and `%PROGRAMDATA%`.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 1809 (x64) | Windows 11 23H2 (x64) |
| CPU | 1.5 GHz dual-core | 2.5 GHz quad-core |
| RAM | 2 GB | 8 GB |
| Display | 1024x768 | 1920x1080 |
| Storage | 250 MB free | 1 GB free (logs, cache) |
| Network | 10 Mbps down | 50 Mbps down for 4K streaming |

## Key Features

* **Protocol Selection** , switches between WireGuard, OpenVPN UDP/TCP, IKEv2, and L2TP per profile.
* **Split Tunneling** , excludes named executables or IP ranges from the tunnel by path or CIDR.
* **Kill Switch** , blocks all non-tunnel egress at the filter-driver level when the tunnel drops.
* **DNS Leak Protection** , forces DNS through the tunnel resolver and rejects DHCP-supplied servers.
* **Global Server Grid** , reconnects to alternate endpoints when the chosen region exceeds latency thresholds.
* **Auto-Connect Rules** , engages the tunnel on untrusted SSID detection or at user logon.
* **Streaming Mode** , selects optimized endpoints for specific catalog regions on demand.
* **Helper CLI** , drives connect, disconnect, status, and region changes from scripts and task scheduler.

## Configuration

| Path | Purpose |
|------|---------|
| `%LOCALAPPDATA%\PureVPN\` | Per-user client state, cached server list, UI preferences |
| `%APPDATA%\PureVPN\profiles\` | Saved connection profiles (`.pvpn` JSON blobs) |
| `%PROGRAMDATA%\PureVPN\config\` | Machine-wide defaults, policy overrides from IT |
| `%PROGRAMDATA%\PureVPN\logs\` | Service, tunnel, and kill-switch logs |
| `%LOCALAPPDATA%\PureVPN\cache\` | Endpoint latency cache and streaming catalog map |
| `%PROGRAMDATA%\PureVPN\drivers\` | TAP/WireGuard adapter and filter driver staging |

| Setting | Default | Notes |
|---------|---------|-------|
| Auto-Connect on Logon | Off | Toggle under Settings > General; ignored if a policy override exists |
| Kill Switch | On | Disables all non-tunnel traffic on drop; requires service restart to change |
| Protocol | WireGuard | Per-profile override supported; see Protocol Comparison |
| Split Tunnel | Off | Path or CIDR lists; requires elevation to edit |
| DNS Mode | Tunnel DNS | Options: Tunnel DNS, Custom, System |
| Update Channel | Stable | Switch to Beta to receive new protocol builds early |
| Log Level | Info | Raise to Debug only while reproducing a fault; logs grow fast |
| Telemetry | Off | Can be forced On by machine policy, not by per-user toggle |

## Protocol Comparison

| Protocol | Throughput (Mbps) | Latency Overhead | CPU Usage | When to Pick |
|----------|-------------------|------------------|-----------|--------------|
| WireGuard | 780 | Low (~5 ms) | Lowest | Default choice on modern Windows; best throughput |
| OpenVPN UDP | 540 | Medium (~12 ms) | Moderate | Networks that block UDP-heavy patterns |
| OpenVPN TCP | 310 | High (~30 ms) | High | Restrictive firewalls that only pass TCP 443 |
| IKEv2 | 620 | Low (~7 ms) | Low | Laptops moving between Wi-Fi and cellular tethering |
| L2TP/IPsec | 210 | High (~35 ms) | Moderate | Legacy interop; not recommended unless required |

## Keyboard Shortcuts

| Action | Shortcut |
|--------|----------|
| Open main window | Ctrl + Shift + P |
| Connect / disconnect | Ctrl + Shift + C |
| Toggle kill switch | Ctrl + Shift + K |
| Cycle to next region | Ctrl + Shift + R |
| Open split tunneling | Ctrl + Shift + T |
| Copy current IP to clipboard | Ctrl + Shift + I |
| Copy connected server hostname | Ctrl + Shift + H |
| Open log folder | Ctrl + Shift + L |
| System tray: connect/disconnect | Double-click tray icon |
| System tray: quick menu | Right-click tray icon |

## Command-Line Options

| Flag | Argument | Purpose |
|------|----------|---------|
| `--connect` | region code | Establish tunnel to the named region (e.g. `us-ny`) |
| `--disconnect` | none | Tear down the active tunnel cleanly |
| `--status` | none | Print connection state, IP, and protocol as JSON |
| `--list-regions` | none | Enumerate available regions with current latency |
| `--protocol` | `wireguard` / `openvpn-udp` / `openvpn-tcp` / `ikev2` | Force protocol for the session |
| `--split-exclude` | path or CIDR | Add an exclusion to the active split-tunnel set |
| `--killswitch` | `on` / `off` | Toggle kill switch (requires elevation) |
| `--log-level` | `info` / `debug` / `warn` | Set service log verbosity for the session |

```
purevpn-cli --connect us-ny --protocol wireguard --killswitch on --log-level info
```

| Exit Code | Meaning |
|-----------|---------|
| 0 | Success |
| 1 | Generic failure |
| 2 | Invalid argument or unknown region |
| 3 | Service not running or access denied |
| 4 | Tunnel negotiation timeout |

## Troubleshooting

### Tunnel Connects but No Internet

Adapter shows connected yet browsers time out; typically a DNS or MTU mismatch after a network change.

1. Run `purevpn-cli --status` and confirm the reported IP differs from your ISP's public IP.
2. Switch DNS Mode to Custom and enter a resolver reachable through the tunnel.
3. Lower the tunnel MTU in profile settings to 1380 and reconnect.
4. Restart the PureVPN background service from Services (services.msc), then reconnect.

### Streaming Catalog Still Shows Local Content

Region-locked catalog returns home-country listings despite a foreign endpoint.

1. Pick a region flagged for that catalog in Streaming Mode rather than a generic endpoint.
2. Clear the browser's cached geolocation by launching an Incognito or InPrivate window.
3. Disable split tunneling for the browser executable if it was excluded.
4. Confirm no fallback route exists: run `purevpn-cli --status` and verify the exit IP geolocates to the target country.

### Kill Switch Blocks All Traffic After Disconnect

Traffic is dropped machine-wide after a clean disconnect; filter rules were not torn down.

1. Confirm the PureVPN service is running; the filter driver persists if the service is stopped.
2. Run `purevpn-cli --killswitch off` from an elevated prompt to flush the rules.
3. Reconnect once to re-arm, then disconnect via the tray menu rather than killing the process.
4. Reboot if the filter driver remains loaded.

### Elevated Apps Bypass the Tunnel

Traffic from services or admin-level apps leaves through the physical adapter.

1. Enable split tunneling and explicitly include the service executable paths.
2. Grant the PureVPN service LocalSystem rights if policy currently runs it as a network user.
3. Reconnect so the filter driver reloads against the elevated token.
4. Verify with `purevpn-cli --status` that the tunnel is the default route for the affected process.

## FAQ

### Can Purevpn Premium route specific apps outside the tunnel?

Yes. Split tunneling accepts executable paths and CIDR ranges, so selected applications reach the internet through the physical adapter while everything else uses the tunnel. Edits require an elevated session.

### Does the kill switch survive a Windows reboot?

The filter driver is re-armed at boot only if the background service starts and the last known state was On. If the service is set to Manual, the switch stays inactive until the service runs.

### Does Purevpn Premium support IPv6 inside the tunnel?

The client supports IPv6 leak protection and tunnels IPv6 when the chosen endpoint and protocol allow it. L2TP endpoints are IPv4-only, so IPv6 traffic is blocked rather than tunneled.

## Notes

Purevpn Premium is a product of its respective vendor. Windows, Windows 10, and Windows 11 are trademarks of Microsoft Corporation. This page documents client behavior for reference and is not affiliated with either vendor.