use crate::core::database::Database;

pub async fn handle() {
    let pool = Database::connection();

    println!("Running database migrations...");
    match Database::migrate(&pool).await {
        Ok(()) => println!("Migrations completed successfully!"),
        Err(err) => {
            eprintln!("Error running migrations: {err:?}");
            std::process::exit(1);
        },
    }
}
