//! VeloRS Repair Tools
//!
//! IMPORTANT: VeloRS's current player inventory snapshot exposes item id,
//! count and meta, but not the complete original item component/NBT payload.
//! inventory.set_item can apply NBT, so this plugin resets Damage to zero,
//! but the replacement stack cannot preserve enchantments/custom components.
//! Use this on plain, unenchanted tools only until VeloRS exposes full stack
//! serialization to plugins.

use serde_json::{json, Value};
use velors_plugin_sdk::*;

#[derive(Default)]
struct RepairTools;

impl Plugin for RepairTools {
    const EVENTS: &'static [EventSpec] = &[];
    const COMMANDS: &'static [CommandSpec] = &[
        CommandSpec::new("repair", "Repair the selected tool (plain tools only)")
            .permission("repair.use"),
    ];

    fn on_enable(&mut self, ctx: &mut Context) {
        ctx.info("VeloRS Repair Tools v1.0.0 enabled");
    }

    fn on_command(
        &mut self,
        ctx: &mut Context,
        cmd: &CommandContext,
    ) -> Result<String, String> {
        if cmd.sender.name == "CONSOLE" {
            return Err("This command can only be used by a player.".into());
        }

        let snapshot = ctx.host_call(
            "player.inventory",
            json!({"player": cmd.sender.name}),
        );

        if let Some(error) = snapshot.get("error").and_then(Value::as_str) {
            return Err(format!("Could not read inventory: {error}"));
        }

        let inventory = snapshot.get("inventory")
            .ok_or_else(|| "Inventory data is unavailable. Try again in a moment.".to_string())?;

        let slot = inventory.get("selected_slot")
            .and_then(Value::as_u64)
            .ok_or_else(|| "Could not determine your selected hotbar slot.".to_string())?;

        if slot > 8 {
            return Err("Invalid selected hotbar slot.".into());
        }

        let stack = inventory.get("slots")
            .and_then(Value::as_array)
            .and_then(|slots| slots.get(slot as usize))
            .ok_or_else(|| "Could not read the selected item slot.".to_string())?;

        if stack.is_null() {
            return Err("Hold a tool in your hand before using /repair.".into());
        }

        let item = stack.get("item")
            .and_then(Value::as_str)
            .ok_or_else(|| "The selected slot has no valid item id.".to_string())?;

        let count = stack.get("count")
            .and_then(Value::as_i64)
            .unwrap_or(1);

        if count <= 0 {
            return Err("The selected slot is empty.".into());
        }

        if !is_repairable(item) {
            return Err("This item is not a supported damageable tool.".into());
        }

        // Recreate the selected stack with zero damage. The current public
        // inventory snapshot does not expose enchantments/custom components.
        let result = ctx.host_call(
            "inventory.set_item",
            json!({
                "player": cmd.sender.name,
                "slot": slot,
                "item": item,
                "count": count,
                "nbt": "{Damage:0}"
            }),
        );

        if result.get("error").is_some() {
            return Err(format!("Repair failed: {}", result["error"]));
        }

        ctx.send_message(
            &cmd.sender,
            "§aRepair action queued. §eNote: this build is intended for plain, unenchanted tools; enchantments/custom data may not be preserved by the current VeloRS inventory API.",
        );

        Ok(format!("Repair queued for {item}."))
    }
}

fn is_repairable(item: &str) -> bool {
    let path = item.rsplit(':').next().unwrap_or(item);
    const SUFFIXES: &[&str] = &[
        "_sword", "_pickaxe", "_axe", "_shovel", "_hoe",
    ];
    SUFFIXES.iter().any(|suffix| path.ends_with(suffix))
        || matches!(
            path,
            "bow"
                | "crossbow"
                | "trident"
                | "fishing_rod"
                | "shield"
                | "elytra"
                | "shears"
                | "flint_and_steel"
                | "brush"
                | "mace"
                | "carrot_on_a_stick"
                | "warped_fungus_on_a_stick"
        )
}

export_plugin!(RepairTools);
