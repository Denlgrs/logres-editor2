use logres_editor::logres_editor::LogresEditor;
use logres_editor::logres_editor::load_patch_groups;
use logres_editor::logres_editor::load_ui;
use logres_editor::logres_editor::PatchUI;
use tauri::command;

#[command]
fn load_patches() -> Result<Vec<PatchUI>, String> {
    let patches = load_ui();
    Ok(patches)
}

#[command]
fn set_patch_enabled(id: String, enabled: bool) {
    println!("patch: {} → {}", id, enabled);

	let logres_editor = LogresEditor::new();
	let groups = load_patch_groups();

	if enabled {
		logres_editor.enable_group(&groups, id.as_str());
	} else {
		logres_editor.disable_group(&groups, id.as_str());
	}
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
				set_patch_enabled,
				load_patches
		])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
