//! VeloRS RTP — configurable random teleport with landing checks.
//! Author: amiralirezayat

use serde_json::{json, Value};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};
use velors_plugin_sdk::*;

static RNG_COUNTER: AtomicU64 = AtomicU64::new(0);

#[derive(Default)]
struct Rtp;

impl Plugin for Rtp {
    const EVENTS: &'static [EventSpec] = &[];
    const COMMANDS: &'static [CommandSpec] = &[
        CommandSpec::new("rtp", "Teleport to a random safe location")
            .permission("rtp.use")
            .params(&["radius:integer:optional"]),
    ];

    fn on_enable(&mut self, ctx: &mut Context) {
        ctx.info("VeloRS RTP v1.0.0 enabled");
    }

    fn on_command(
        &mut self,
        ctx: &mut Context,
        cmd: &CommandContext,
    ) -> Result<String, String> {
        if cmd.sender.name == "CONSOLE" {
            return Err("§c/rtp can only be used by a player.".into());
        }

        let cfg = ctx.config();
        let min_radius = config_u64(&cfg, "min_radius", 250).clamp(1, 30_000);
        let max_radius = config_u64(&cfg, "max_radius", 3_000)
            .clamp(min_radius, 30_000);
        let cooldown = config_u64(&cfg, "cooldown_seconds", 300).min(86_400);
        let attempts = config_u64(&cfg, "attempts", 12).clamp(1, 32) as usize;
        let min_y = config_i64(&cfg, "min_y", -64).clamp(-64, 319);
        let max_y = config_i64(&cfg, "max_y", 319).clamp(min_y, 319);

        let radius = if let Some(raw) = cmd.args.first() {
            let requested = raw.parse::<u64>()
                .map_err(|_| "§cUsage: /rtp [radius]".to_string())?;
            if requested < min_radius || requested > max_radius {
                return Err(format!(
                    "§cRadius must be between {} and {} blocks.",
                    min_radius, max_radius
                ));
            }
            requested
        } else {
            max_radius
        };

        // Cooldown is persisted by the plugin host, so it survives restarts.
        let key = format!("cooldown:{}", cmd.sender.name.to_lowercase());
        let now = unix_seconds();
        let last = ctx.kv_get(&key).as_u64().unwrap_or(0);
        let elapsed = now.saturating_sub(last);
        if last > 0 && elapsed < cooldown {
            let remaining = cooldown - elapsed;
            return Err(format!(
                "§eWait {}m {}s before using /rtp again.",
                remaining / 60,
                remaining % 60
            ));
        }

        let (origin_x, origin_y, origin_z) = cmd.sender.position;
        if !origin_x.is_finite() || !origin_z.is_finite()
            || origin_x < -29_999_000.0 || origin_x > 29_999_000.0
            || origin_z < -29_999_000.0 || origin_z > 29_999_000.0
        {
            return Err("§cYour current position is unavailable or outside world bounds.".into());
        }

        let mut seed = now
            ^ RNG_COUNTER.fetch_add(1, Ordering::Relaxed).wrapping_mul(0x9E3779B97F4A7C15)
            ^ hash_name(&cmd.sender.name)
            ^ origin_x.to_bits()
            ^ origin_z.to_bits();

        for _ in 0..attempts {
            let (dx, dz) = random_offset(&mut seed, min_radius, radius);
            let x = origin_x.floor() as i64 + dx;
            let z = origin_z.floor() as i64 + dz;

            if x.abs() > 29_999_000 || z.abs() > 29_999_000 {
                continue;
            }

            if let Some(y) = find_safe_y(
                ctx, x, z, cmd.sender.dimension, min_y, max_y,
                origin_y.floor() as i64,
            ) {
                let destination = json!({
                    "player": cmd.sender.name,
                    "position": {
                        "x": x as f64 + 0.5,
                        "y": y as f64,
                        "z": z as f64 + 0.5
                    }
                });
                let result = ctx.host_call("player.teleport", destination);
                if result.get("error").is_some() {
                    return Err(format!("§cTeleport failed: {}", result["error"]));
                }
                if result.get("queued").and_then(Value::as_bool) != Some(true) {
                    return Err("§cThe server did not accept the teleport request.".into());
                }

                ctx.kv_set(&key, json!(now));
                ctx.send_title(
                    &cmd.sender,
                    "§aRandom Teleport",
                    &format!("§fX: {}  Y: {}  Z: {}", x, y, z),
                );
                return Ok(format!(
                    "§aTeleported! §7X: {} §8| §7Y: {} §8| §7Z: {}",
                    x, y, z
                ));
            }
        }

        Err("§cNo safe location found. Try again or increase the search attempts in config.toml.".into())
    }
}

fn config_u64(cfg: &Value, key: &str, default: u64) -> u64 {
    cfg.get(key).and_then(Value::as_u64).unwrap_or(default)
}

fn config_i64(cfg: &Value, key: &str, default: i64) -> i64 {
    cfg.get(key).and_then(Value::as_i64).unwrap_or(default)
}

fn unix_seconds() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs()).unwrap_or(0)
}

fn hash_name(name: &str) -> u64 {
    name.bytes().fold(0xcbf29ce484222325u64, |h, b| {
        (h ^ b as u64).wrapping_mul(0x100000001b3)
    })
}

fn next_random(seed: &mut u64) -> u64 {
    // SplitMix64: lightweight deterministic generator seeded per command.
    *seed = seed.wrapping_add(0x9E3779B97F4A7C15);
    let mut z = *seed;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
    z ^ (z >> 31)
}

fn random_unit(seed: &mut u64) -> f64 {
    (next_random(seed) >> 11) as f64 / ((1u64 << 53) as f64)
}

fn random_offset(seed: &mut u64, min_radius: u64, max_radius: u64) -> (i64, i64) {
    let angle = random_unit(seed) * std::f64::consts::TAU;
    let min_sq = (min_radius as f64).powi(2);
    let max_sq = (max_radius as f64).powi(2);
    let distance = (min_sq + random_unit(seed) * (max_sq - min_sq)).sqrt();
    (
        (angle.cos() * distance).round() as i64,
        (angle.sin() * distance).round() as i64,
    )
}

fn read_block(ctx: &Context, x: i64, y: i64, z: i64, dimension: i32) -> Option<String> {
    let result = ctx.host_call("world.get_block", json!({
        "x": x, "y": y, "z": z, "dimension": dimension
    }));
    result.get("block").and_then(Value::as_str).map(str::to_string)
}

fn is_air(block: &str) -> bool {
    matches!(short_name(block), "air" | "cave_air" | "void_air")
}

fn short_name(block: &str) -> &str {
    block.rsplit(':').next().unwrap_or(block)
}

fn is_hazard(block: &str) -> bool {
    let name = short_name(block);
    [
        "water", "flowing_water", "lava", "flowing_lava", "fire",
        "soul_fire", "magma_block", "cactus", "campfire", "soul_campfire",
        "powder_snow", "sweet_berry_bush", "pointed_dripstone",
        "end_portal", "end_gateway", "portal", "nether_portal",
        "wither_rose", "torchflower", "web",
    ].iter().any(|bad| name == *bad)
}

fn likely_non_solid(block: &str) -> bool {
    let n = short_name(block);
    [
        "torch", "wall_torch", "soul_torch", "redstone_torch",
        "redstone_wall_torch", "flower", "tulip", "orchid", "dandelion",
        "poppy", "allium", "azure_bluet", "cornflower", "lily_of_the_valley",
        "sapling", "rail", "powered_rail", "detector_rail", "activator_rail",
        "lever", "button", "stone_button", "oak_button", "spruce_button",
        "pressure_plate", "carpet", "snow_layer", "vine", "ladder",
        "tripwire", "tripwire_hook", "redstone_wire", "sign", "wall_sign",
        "banner", "wall_banner", "tallgrass", "short_grass", "fern",
        "deadbush", "seagrass", "kelp", "lily_pad", "sugar_cane",
        "bamboo_sapling", "azalea", "hanging_roots",
    ].iter().any(|bad| n == *bad)
        || n.ends_with("_torch")
        || n.ends_with("_flower")
        || n.ends_with("_sapling")
        || n.ends_with("_carpet")
        || n.ends_with("_pressure_plate")
        || n.ends_with("_button")
}

fn find_safe_y(
    ctx: &Context,
    x: i64,
    z: i64,
    dimension: i32,
    min_y: i64,
    max_y: i64,
) -> Option<i64> {
    // Scan from the configured ceiling down; feet and head must be air,
    // while the block below must be a non-hazardous likely-solid surface.
    // Reserve two valid blocks above the ground for the player's body.
    let top_ground_y = max_y.min(317);
    for ground_y in (min_y..=top_ground_y).rev() {
        let feet_y = ground_y + 1;
        let head_y = ground_y + 2;
        let ground = read_block(ctx, x, ground_y, z, dimension)?;
        if is_air(&ground) || is_hazard(&ground) || likely_non_solid(&ground) {
            continue;
        }
        let feet = read_block(ctx, x, feet_y, z, dimension)?;
        if !is_air(&feet) {
            continue;
        }
        let head = read_block(ctx, x, head_y, z, dimension)?;
        if !is_air(&head) {
            continue;
        }
        return Some(feet_y);
    }
    None
}

export_plugin!(Rtp);
