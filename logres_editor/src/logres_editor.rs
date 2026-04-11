use serde::{ Serialize, Deserialize };
use crate::{ process_editor::*};
use windows::Win32::Foundation::*;
use std::collections::HashMap;
use std::path::PathBuf;

type PatchGroups = HashMap<String, Vec<String>>;

fn get_path(filename: &str) -> PathBuf {
    let mut path = std::env::current_exe().expect("failed to get current exe path");

    path.pop(); // remove exe name
    path.push(filename);
    path
}

pub fn load_patch_groups() -> PatchGroups {
    let path = get_path("patch_groups.json");

    let json = std::fs::read_to_string(path).expect("failed to read patch_groups.json");

    serde_json::from_str(&json).expect("failed to parse patch_groups.json")
}

fn load_patches() -> PatchFile {
    let path = get_path("patches.json");

    let json = std::fs::read_to_string(path).expect("failed to read patches.json");

    serde_json::from_str(&json).expect("failed to parse patches.json")
}

pub fn load_ui() -> Vec<PatchUI> {
    let path = get_path("patches_ui.json");

    let json = std::fs::read_to_string(path).expect("failed to read patches_ui.json");

    serde_json::from_str(&json).expect("failed to parse patches_ui.json")
}

fn parse_hex_usize(s: &str) -> usize {
    usize::from_str_radix(s.trim_start_matches("0x"), 16).unwrap()
}

#[derive(Deserialize)]
struct Patch {
    rva: String,
    enable: Vec<u8>,
    disable: Vec<u8>,
}

#[derive(Deserialize)]
struct PatchFile {
    patches: HashMap<String, Patch>,
}

#[derive(Serialize, Deserialize)]
pub struct PatchUI {
    id: String,
    name: String,
    enabled: bool,
}

pub struct LogresEditor {
    pid: u32,
    logres_base: usize
}

impl LogresEditor {
    pub fn new() -> Self {
        let process_name: String = "logres_andapp.exe".to_string();
        let pid: u32 = get_process_id_from_process_name(process_name).unwrap();
        // println!("pid: {}", pid);

        let process_handle: HANDLE = open_process(pid);
        let modules_names_and_handle = get_modules_names_and_handle(process_handle);
        let logres_base = modules_names_and_handle["logres_andapp.exe"].0 as usize;
        close_handle(process_handle);

        LogresEditor {
            pid,
            logres_base
        }
    }

    pub fn enable_group(&self, groups: &PatchGroups, group_name: &str) {
        if let Some(patches) = groups.get(group_name) {
            for patch in patches {
                self.enable_patch(patch);
            }
        }
    }

    pub fn disable_group(&self, groups: &PatchGroups, group_name: &str) {
        if let Some(patches) = groups.get(group_name) {
            for patch in patches {
                self.disable_patch(patch);
            }
        }
    }

    pub fn apply_patch(&self, name: &str, enable: bool) {
        let process_handle = open_process(self.pid);

        let patches = load_patches();
        let patch = &patches.patches[name];

        let rva = parse_hex_usize(&patch.rva);

        let bytes = if enable { &patch.enable } else { &patch.disable };

        write_process_memory(process_handle, self.logres_base + rva, bytes.clone());

        close_handle(process_handle);
    }

    pub fn enable_patch(&self, name: &str) {
        self.apply_patch(name, true);
    }

    pub fn disable_patch(&self, name: &str) {
        self.apply_patch(name, false);
    }
}

#[derive(Serialize, Deserialize, Debug)]
struct Position {
    x: f32,
    y: f32,
}
