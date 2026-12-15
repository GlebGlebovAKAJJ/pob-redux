use std::path::PathBuf;

use pob_engine::{Engine, EngineConfig};
use serde_json::{Value, json};

#[test]
fn structured_notes_export_as_plain_planner_text() {
    let root = std::env::var_os("POB_ROOT").map(PathBuf::from).unwrap_or_else(|| {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../src-tauri/resources/pob")
    });
    if !root.join("Launch.lua").is_file() {
        eprintln!("skipping: no PoB data (run pob-sync or set POB_ROOT)");
        return;
    }
    let user_dir =
        std::env::temp_dir().join(format!("pob-engine-planner-notes-{}", std::process::id()));
    let engine = Engine::boot(EngineConfig {
        pob_root: root,
        user_dir: user_dir.clone(),
        cache_dir: None,
        data_dir: None,
    })
    .expect("boot");
    let text = concat!(
        "^7# Campaign {#campaign}\n",
        "[Go to campaign](#campaign) and [external](https://example.com/guide).\n",
        "::: details Rewards\n",
        "Take the **skill point**.[^1]\n",
        "::: details Optional\n",
        "Extra rewards\n",
        ":::\n",
        ":::\n",
        "[^1]: Complete the quest.\n",
        "```\n",
        "::: details literal\n",
        "[outside](#literal)\n",
        ":::\n",
        "```\n",
        "::: details Unclosed",
    );
    engine.call("set_notes", &json!({"text": text})).expect("write Notes");
    let exported = engine.call("export_game_build", &json!({"notes": true})).expect("export build");
    let file: Value =
        serde_json::from_str(exported["files"][0]["json"].as_str().expect("file JSON"))
            .expect("parse export");
    assert_eq!(
        file["description"],
        concat!(
            "Campaign\n",
            "Go to campaign and external (https://example.com/guide).\n",
            "Rewards\n",
            "Take the skill point.[1]\n",
            "Optional\n",
            "Extra rewards\n",
            "[1]: Complete the quest.\n",
            "::: details literal\n",
            "[outside](#literal)\n",
            ":::\n",
            "::: details Unclosed",
        )
    );
    assert_eq!(engine.call("get_notes", &Value::Null).expect("read Notes")["text"], text);
    let _ = std::fs::remove_dir_all(user_dir);
}
