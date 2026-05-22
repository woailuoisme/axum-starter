use crate::commands::output::{self, TaskStatus};
use std::path::Path;

pub fn handle() {
    let key: Vec<u8> = (0..32).map(|_| rand::random::<u8>()).collect();
    let key_hex: String = key.iter().map(|b| format!("{b:02x}")).collect();

    match update_env_file(&key_hex) {
        Ok(created) => {
            output::task("Generate application key", TaskStatus::Done);
            output::table(
                ("Variable", "Value"),
                &[
                    ("APP_KEY", &key_hex),
                    ("JWT_SECRET", &key_hex),
                    (".env", if created { "created" } else { "updated" }),
                ],
            );
            output::newline();
        },
        Err(err) => {
            output::task("Generate application key", TaskStatus::Failed);
            output::error(&format!("{err:?}"));
            std::process::exit(1);
        },
    }
}

/// Returns `true` if the file was newly created, `false` if updated.
fn update_env_file(key: &str) -> std::io::Result<bool> {
    let env_path = Path::new(".env");
    if !env_path.exists() {
        std::fs::write(env_path, format!("APP_KEY={key}\nJWT_SECRET={key}\n"))?;
        return Ok(true);
    }

    let content = std::fs::read_to_string(env_path)?;
    let mut lines: Vec<String> = content.lines().map(str::to_string).collect();
    let mut has_app_key = false;
    let mut has_jwt_secret = false;

    for line in &mut lines {
        if line.starts_with("APP_KEY=") {
            *line = format!("APP_KEY={key}");
            has_app_key = true;
        } else if line.starts_with("JWT_SECRET=") {
            *line = format!("JWT_SECRET={key}");
            has_jwt_secret = true;
        }
    }

    if !has_app_key {
        lines.push(format!("APP_KEY={key}"));
    }
    if !has_jwt_secret {
        lines.push(format!("JWT_SECRET={key}"));
    }

    std::fs::write(env_path, lines.join("\n") + "\n")?;
    Ok(false)
}
