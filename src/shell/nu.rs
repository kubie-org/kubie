use anyhow::Result;
use std::process::Command;

use crate::shell::ShellSpawnInfo;

// Keeps the user's prompt, whether PROMPT_COMMAND is a closure or a string.
const PROMPT_SCRIPT: &str = r#"
let kubie_original_prompt = $env.PROMPT_COMMAND?
$env.PROMPT_COMMAND = {||
    let original = match ($kubie_original_prompt | describe) {
        "closure" => (do $kubie_original_prompt),
        "nothing" => "",
        _ => $kubie_original_prompt,
    }
    let kubie = try { ^$env.KUBIE_EXE info prompt --shell nu } catch { "" }
    $"($kubie)\n($original)"
}
"#;

pub fn spawn_shell(info: &ShellSpawnInfo) -> Result<()> {
    let mut cmd = Command::new("nu");
    if !info.settings.prompt.disable {
        cmd.arg("-e");
        cmd.arg(PROMPT_SCRIPT);
    }
    info.env_vars.apply(&mut cmd);

    let mut child = cmd.spawn()?;
    child.wait()?;
    Ok(())
}
