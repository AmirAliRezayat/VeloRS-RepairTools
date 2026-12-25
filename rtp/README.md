# VeloRS RTP

**Author:** amiralirezayat  
**Version:** 1.0.0  
**Platform:** VeloRS Minecraft Bedrock server (native Rust plugin)

A configurable random-teleport plugin with a persistent per-player cooldown, random annulus selection, configurable search attempts, and a three-block landing check.

## Commands

| Command | Description |
|---|---|
| `/rtp` | Randomly teleport within the configured maximum radius |
| `/rtp <radius>` | Use a custom radius between configured minimum and maximum |

Permission: `rtp.use` (default: everyone).

## Features

- Random location around the player's current position, in the current dimension.
- Random distance distributed across an annulus (not just a square).
- Checks ground, feet and head blocks before selecting a destination.
- Avoids common hazards and blocks likely to have no full standing surface.
- Persistent cooldown stored through VeloRS plugin KV.
- Configurable minimum/maximum radius, cooldown, attempts and Y scan range.
- User feedback includes destination coordinates and cooldown remaining.

## Build

Requires Rust and Cargo. From this directory:

```bash
cargo build --release
```

Copy these files into `plugins/velors-rtp/`:

- Linux: `target/release/libvelors_rtp.so`
- Windows: `target/release/velors_rtp.dll` (change `runtime.entry` in the manifest accordingly)
- `velors-plugin.toml`
- `config.default.toml` (VeloRS copies this to `config.toml` on first load)

Restart VeloRS after installing a native plugin. Native plugins are loaded in-process and are not hot-unloaded.

## Configuration

Edit the generated `config.toml`:

```toml
min_radius = 250
max_radius = 3000
cooldown_seconds = 300
attempts = 24
min_y = -64
max_y = 319
```

The optional radius in `/rtp <radius>` must be between `min_radius` and `max_radius`.

## Safety notes

VeloRS currently exposes block names and runtime IDs to plugins, not a general collision-shape/standability query. This plugin therefore uses conservative block-name heuristics plus air checks; it cannot guarantee every modded block has a safe collision surface. Test on a staging world before production use. It scans up to the configured Y range for each candidate, so very high attempt counts can increase command latency.

The plugin teleports only after it finds a candidate and the host accepts the teleport action. It does not teleport to unloaded/unknown data when a block read fails.

## SDK

Uses the official `velors-plugin-sdk` from https://github.com/velors-mc/VeloRS.
