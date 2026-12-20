//! Perk gate for Horizonmatica (the registry mod `horizonmatica`, unchanged): on a server with
//! progression, Horizonmatica opens only with the "Принтер" perk (`client = "printer"` in
//! progression's table). Without it its menu closes as it opens, its keys do nothing and its
//! `/hm` (`/horizonmatica`) commands are refused, so no schematic loads and the printer can't run.
//!
//! Single player (no perk list from the server) is not gated. It reads the perks serverkeys got
//! from the server; Horizonmatica's own code is not touched. The perk's tiers (printer speed)
//! aren't applied: another mod can't change Horizonmatica's settings.

use mod_api::*;
use std::sync::Mutex;

const TARGET: &str = "horizonmatica";
const PERK: &str = "printer";
const LOCKED: &str = "Horizonmatica: вивчи перк «Принтер» у прогресії (гілка будівництва)";

static SAID: Mutex<(u64, u64)> = Mutex::new((0, 0));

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
    let _ = host.chat_line(Text::literal(LOCKED));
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
    fn commands() {
        assert!(super::horizonmatica_command("hm printer"));
        assert!(super::horizonmatica_command("/horizonmatica load x.litematic"));
        assert!(!super::horizonmatica_command("home"));
    }
}
