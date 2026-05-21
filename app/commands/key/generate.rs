use std::path::Path;

pub fn handle() {
    let key: Vec<u8> = (0..32).map(|_| rand::random::<u8>()).collect();
    let key_hex: String = key.iter().map(|b| format!("{b:02x}")).collect();

    if let Err(err) = update_env_file(&key_hex) {
        eprintln!("Failed to update .env file: {err:?}");
        std::process::exit(1);
    }
}

fn update_env_file(key: &str) -> std::io::Result<()> {
    let env_path = Path::new(".env");
    if !env_path.exists() {
        std::fs::write(env_path, format!("APP_KEY={key}\nJWT_SECRET={key}\n"))?;
        println!("Created .env with generated key.");
        return Ok(());
    }

    let content = std::fs::read_to_string(env_path)?;
    let mut lines: Vec<String> = content
        .lines()
        .map(std::string::ToString::to_string)
        .collect();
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
    println!("Updated .env file with generated APP_KEY and JWT_SECRET.");
    Ok(())
}
