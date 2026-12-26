//! Perk gate for Horizonmatica (our `horizonmatica_plus`, Horizonmatica+ 0.6.2 or later): on a server with
//! progression, Horizonmatica opens only with the "Принтер" perk (`client = "printer"` in
//! progression's table). Without it its menu closes as it opens, its keys do nothing, its
//! `/hm` (`/horizonmatica`) commands are refused, and (0.6.3, `set_locked`) its selection tool,
//! easy place and outlines are off, so no schematic loads, no area is marked and the printer can't run.
//!
//! Single player (no perk list from the server) is not gated. It reads the perks serverkeys got
//! from the server. The perk's tiers are the printer's speed: Horizonmatica is told the least ticks
//! between two blocks (`horizonmatica_plus::set_pace`), whatever its own setting says.
//!
//! Its language files hold Horizonmatica's own Ukrainian and Russian texts (`horizonmatica.*`),
//! which it ships without.

use mod_api::*;
use std::sync::Mutex;

const TARGET: &str = "horizonmatica_plus";
const PERK: &str = "printer";
/// The least ticks between two blocks of the printer at tiers I, II and III (it asks for 3 unless
/// told otherwise: `/hm printer speed`, or its menu).
const PACE: [u32; 3] = [3, 2, 1];

static SAID: Mutex<(u64, u64)> = Mutex::new((0, 0));
/// The least ticks between two blocks at the perk's tier; no perk list from the server: no limit.
fn pace(tier: Option<u32>) -> u32 {
    tier.map_or(1, |t| PACE[(t.max(1) as usize - 1).min(PACE.len() - 1)])
}

fn locked() -> bool {
    serverkeys::client_perk_tier(PERK) == Some(0)
}

fn say(host: &mut dyn ClientHost) {
    {
        let mut s = SAID.lock().unwrap();
        if s.0 < s.1 {
            return;
        }
        s.1 = s.0 + 40;
    }
    let line = host.translate("perkgate_horizonmatica.locked").unwrap_or_else(|| "Horizonmatica: learn the Printer perk first".to_owned());
    let _ = host.chat_line(Text::literal(line));
}

/// Every key Horizonmatica registers (its `BINDS`, Options > Controls > Horizonmatica).
const KEYS: &[&str] = &[
    "open_menu", "toggle_render", "layer_up", "layer_down", "layer_mode", "toggle_printer", "toggle_easy_place", "toggle_materials", "move_mode", "toggle_tool", "reload", "rotate_cw", "rotate_ccw", "mirror_next", "here", "show_toggle", "select_next", "select_prev", "unload", "unload_all", "area_pos1", "area_pos2", "area_clear", "materials_copy", "folder",
];

/// `hm ...`, `/horizonmatica ...`: any of Horizonmatica's commands.
fn horizonmatica_command(command: &str) -> bool {
    matches!(command.trim_start_matches('/').split_whitespace().next(), Some("hm" | "horizonmatica"))
}

#[derive(Default)]
struct PerkGateHorizonmatica;

#[mod_api::horizon_mod]
impl Hooks for PerkGateHorizonmatica {
    /// Before Horizonmatica reads its keys (after the tick): they lose their clicks.
    #[listener(priority = 100)]
    fn client_tick_pre(&self, host: &mut dyn ClientHost, _: &mut ClientTickPreEvent) {
        SAID.lock().unwrap().0 += 1;
        #[cfg(feature = "horizonmatica_plus")]
        horizonmatica_plus::set_pace(pace(serverkeys::client_perk_tier(PERK)));
        // Without the perk the selection tool, easy place and the outlines are off too: they go
        // by the mouse and the drawing, not by the keys taken below.
        #[cfg(feature = "horizonmatica_plus")]
        horizonmatica_plus::set_locked(locked());
        if !locked() {
            return;
        }
        let mut took = false;
        for key in KEYS {
            while host.consume_click(TARGET, key) {
                took = true;
            }
        }
        if took {
            say(host);
        }
    }

    /// A menu Horizonmatica opened anyway (its own buttons elsewhere) closes again.
    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        if locked() && host.mod_screen() == Some(TARGET) {
            host.close_screen();
            say(host);
        }
    }

    #[listener(priority = 100)]
    fn command(&self, host: &mut dyn ClientHost, event: &mut CommandEvent<'_>) -> Flow {
        if locked() && horizonmatica_command(event.command) {
            say(host);
            return Flow::Cancel;
        }
        Flow::Continue
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn pace() {
        assert_eq!([None, Some(0), Some(1), Some(2), Some(3), Some(9)].map(super::pace), [1, 3, 3, 2, 1, 1]);
    }

    #[test]
    fn commands() {
        assert!(super::horizonmatica_command("hm printer"));
        assert!(super::horizonmatica_command("/horizonmatica load x.litematic"));
        assert!(!super::horizonmatica_command("home"));
    }
}
