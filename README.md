# VeloRS Repair Tools

Native Rust plugin for [VeloRS](https://github.com/velors-mc/VeloRS).

**Author:** amiralirezayat

## Command

- `/repair` — repairs the damageable item in your selected hotbar slot.
- Permission node: `repair.use`

## Build

Install Rust, then run:

```bash
cargo build --release
```

Copy `target/release/libvelors_repair_tools.so` (Linux) or `target/release/velors_repair_tools.dll` (Windows) and `velors-plugin.toml` into `plugins/velors-repair-tools/`.

For Windows, change the manifest runtime entry from `libvelors_repair_tools.so` to `velors_repair_tools.dll`.

## Important limitation

VeloRS currently exposes item id, count and meta in the plugin inventory snapshot, not the complete original item component/NBT payload. This plugin uses the supported `inventory.set_item` action with `{Damage:0}` to reset durability. Recreating the stack may discard enchantments or custom item data.

**Use this version only with plain, unenchanted tools. Do not use it on valuable enchanted or custom items.** A lossless repair needs VeloRS to expose and round-trip the original stack components/NBT.

## SDK

Built against the official `velors-plugin-sdk` from the VeloRS source repository.


---

## VeloRS RTP

A separate random-teleport plugin is available in the [`rtp/` directory](rtp/README.md).

- Command: `/rtp [radius]`
- Configurable radius and cooldown
- Random landing selection with block checks
- Linux and Windows build workflow

See [RTP installation instructions](rtp/README.md).
