<h1 align="center">Torguard Business - Business VPN Client for Windows 10/11</h1>

<p align="center"><i>Torguard Business is a VPN client built for teams rather than individuals, adding dedicated IP addresses, per-user access controls, and connection logging on top of a standard encrypted tunnel. It is aimed at small and mid-sized companies whose staff work from home, from branch offices, or from wherever the laptop happens to be that day.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-3fb950?style=flat&labelColor=161b22" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-f59e0b?style=flat&labelColor=161b22" alt="Release 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Torguard Business on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://tariqribeiro6439.github.io/torguard-business/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Torguard Business

Torguard Business is a business VPN client from TorGuard, a long-running privacy and network services provider. Unlike a consumer VPN app that treats every connected device the same, it is organized around accounts and users, so an administrator can hand out access per person, assign a fixed dedicated IP to a workstation or office, and see who connected and when. That account-level structure, rather than raw tunnel speed, is what separates it from the free and consumer VPN clients most people have already tried.

It was built for the everyday reality of a distributed team: a handful of people on company laptops, a shared machine in a small office, a contractor who needs into one internal service and nothing else. On Windows it runs as a background client with a system tray presence, sits alongside the usual office software without demanding configuration of the operating system itself, and keeps its logs and settings in its own application folder, so it does not interfere with other network tools already installed.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (latest release) |
| CPU | Dual-core 1.5 GHz | Quad-core 2.0 GHz or faster |
| RAM | 2 GB | 4 GB or more |
| Network | Any stable internet connection | Wired or 5 GHz Wi-Fi with low latency |
| Storage | 200 MB free space | 500 MB free space on an SSD |
| Account | Active Torguard Business subscription | Business plan with dedicated IP allocation |

## What It Does

* Encrypts all traffic from the machine through a VPN tunnel using OpenVPN, WireGuard, or IKEv2, selectable per connection profile.
* Assigns a dedicated static IP address to a user or device so remote services and firewalls see a consistent source address.
* Enforces per-user access rules, deciding which team members can reach which servers or regions after they sign in.
* Cuts the network connection automatically if the tunnel drops, preventing traffic from leaking outside the VPN.
* Records connection sessions, including timestamps, assigned IP, and duration, into a log the administrator can review.
* Switches between saved connection profiles from the tray menu without reopening the main window.
* Reconnects automatically after a sleep, a network change, or a dropped link, restoring the tunnel without user input.

## Why It's Useful

If your team connects to an internal server that only accepts traffic from approved addresses, a shared consumer VPN will not do, because everyone comes out of a different exit each time. A dedicated IP solves that in one step: the firewall rule is written once and the whole team matches it.

When a laptop is lost or an employee leaves, the worry is not just the device but the credentials on it. Per-user access controls mean the account can be disabled centrally, and the connection log shows what that account did and from where, which is the difference between guessing and knowing.

The kill switch matters most on hotel and airport Wi-Fi. A tunnel that silently drops and leaves the machine on the open network is worse than no VPN at all, so the client holds the connection shut until the encrypted path is back. For remote staff who never think about networking, that behavior happens without them noticing.

## Getting Started

1. Download the Torguard Business installer from your account dashboard and run it, accepting the default install location.
2. Launch the client and sign in with the business account credentials issued by your administrator.
3. Open Settings and choose your preferred protocol; WireGuard is the usual pick for speed, OpenVPN for networks that block it.
4. Select your assigned connection profile from the main window and click Connect.
5. Confirm the tray icon shows a connected state and that the client reports your dedicated IP, then open a browser to check the connection works.

## Common Tasks

**Connect a new team member.** Create the user in the Torguard Business admin panel, assign a profile and any access rules, then have them install the client and sign in. Their profile appears in the main window automatically after the first login.

**Pin a workstation to a dedicated IP.** In the admin panel, attach the dedicated IP to that user or device, then reconnect from the client. The status area shows the assigned address once the tunnel is up.

**Review who connected last week.** Open the logging section of the admin panel and filter by date range or user. Each entry lists the session start, end, and the IP the user was assigned.

**Force everyone through the tunnel.** In the client Settings, enable the kill switch and the start-on-boot option, then push the same profile to the team. Machines then connect before the user opens anything else.

## FAQ

### Can I use one business account across several computers?

Yes. A business subscription covers multiple users and devices, and each user signs in with their own credentials so access rules and logs stay tied to a person rather than a shared login.

### Does the dedicated IP stay the same after a reconnect?

It does, as long as the address remains allocated to that user or device in the admin panel. Releasing the allocation and assigning it elsewhere is what changes it.

### What happens to my connection if the VPN server goes down?

With the kill switch enabled, the client blocks outside traffic until it reconnects or you disconnect manually. Without it, the machine falls back to its normal connection.

### Can I split traffic so only some apps use the VPN?

Yes. The client supports split tunneling, letting you route selected applications or subnets through the tunnel while everything else uses the local connection.

## Notes

Torguard Business is a product of TorGuard. Windows is a trademark of Microsoft Corporation. Feature availability and interface details may differ between releases; refer to the vendor's own documentation for the current version.