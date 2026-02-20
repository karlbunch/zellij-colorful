use std::collections::{BTreeMap, HashSet};
use std::time::{SystemTime, UNIX_EPOCH};
use zellij_tile::prelude::*;

#[derive(Default)]
struct State {
    colored_terminal_panes: HashSet<u32>,
    permissions_granted: bool,
}

register_plugin!(State);

impl ZellijPlugin for State {
    fn load(&mut self, _configuration: BTreeMap<String, String>) {
        eprintln!("[zellij-colorful] load(): subscribing to PermissionRequestResult");
        subscribe(&[EventType::PermissionRequestResult, EventType::PaneUpdate]);
        eprintln!("[zellij-colorful] load(): requesting permissions");
        request_permission(&[
            PermissionType::ReadApplicationState,
            PermissionType::ChangeApplicationState,
        ]);
        // Keep selectable until permission flow completes (matches working crew pattern).
    }

    fn update(&mut self, event: Event) -> bool {
        match event {
            Event::PermissionRequestResult(PermissionStatus::Granted) => {
                self.permissions_granted = true;
                eprintln!("[zellij-colorful] permissions granted; subscribing to PaneUpdate");
                set_selectable(false);
            }
            Event::PermissionRequestResult(status) => {
                self.permissions_granted = false;
                eprintln!("[zellij-colorful] permissions not granted: {:?}", status);
            }
            Event::PaneUpdate(pane_manifest) => {
                if !self.permissions_granted {
                    return false;
                }
                self.handle_pane_update(pane_manifest);
            }
            _ => {}
        }
        false
    }

    fn render(&mut self, _rows: usize, _cols: usize) {}
}

impl State {
    fn handle_pane_update(&mut self, pane_manifest: PaneManifest) {
        let mut current_terminal_panes: HashSet<u32> = HashSet::new();

        for pane_infos in pane_manifest.panes.values() {
            for pane in pane_infos {
                if pane.is_plugin {
                    continue;
                }

                current_terminal_panes.insert(pane.id);

                if pane.default_bg.is_some() {
                    self.colored_terminal_panes.insert(pane.id);
                    continue;
                }

                if self.colored_terminal_panes.contains(&pane.id) {
                    continue;
                }

                let bg = random_dark_hex_color(pane.id, self.colored_terminal_panes.len() as u32);
                eprintln!("[zellij-colorful] setting pane {} bg to {}", pane.id, bg);
                set_pane_color(PaneId::Terminal(pane.id), None, Some(bg));
                self.colored_terminal_panes.insert(pane.id);
            }
        }

        self.colored_terminal_panes
            .retain(|pane_id| current_terminal_panes.contains(pane_id));
    }
}

fn random_dark_hex_color(pane_id: u32, colored_count: u32) -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos() as u64);

    // Use wrapping arithmetic so debug wasm builds cannot panic on overflow.
    let mut x = nanos
        ^ ((pane_id as u64) << 32)
        ^ (colored_count as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;

    let r = ((x & 0x7f) as u8).max(0x10);
    let g = (((x >> 8) & 0x7f) as u8).max(0x10);
    let b = (((x >> 16) & 0x7f) as u8).max(0x10);

    format!("#{r:02x}{g:02x}{b:02x}")
}
