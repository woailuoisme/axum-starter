# Storage Module

Laravel-style storage abstraction for Rust, supporting multiple storage drivers including local filesystem, AWS S3, Cloudflare R2, and Garage.

## Architecture

This module follows Laravel's Contract/Facade/Provider/Driver pattern:

- **Contract** (`contracts.rs`): Defines the `Filesystem` trait that all drivers must implement
- **Drivers** (`drivers/`): Concrete implementations (Local, S3, R2, Garage)
- **Manager** (`manager.rs`): Factory that creates driver instances based on configuration
- **Facade** (`facades.rs`): Static API for convenient access

## Supported Drivers

### Local Filesystem
Store files on the local disk.

```toml
[filesystems.disks.local]
driver = "local"
root = "storage/app/private"
```

### AWS S3
Store files on Amazon S3.

```toml
[filesystems.disks.s3]
driver = "s3"
key = "your-access-key"
secret = "your-secret-key"
region = "us-east-1"
bucket = "my-bucket"
endpoint = ""  # Optional: for S3-compatible services
url = ""       # Optional: public URL prefix
```

Environment variables:
- `AWS_ACCESS_KEY_ID`
- `AWS_SECRET_ACCESS_KEY`
- `AWS_DEFAULT_REGION`
- `AWS_BUCKET`
- `AWS_ENDPOINT`

### Cloudflare R2
Store files on Cloudflare R2 (S3-compatible).

```toml
[filesystems.disks.r2]
driver = "r2"
key = "your-r2-access-key"
secret = "your-r2-secret-key"
account_id = "your-cloudflare-account-id"
bucket = "my-bucket"
url = "https://cdn.example.com"  # Optional: custom domain
```

Environment variables:
- `R2_ACCESS_KEY_ID`
- `R2_SECRET_ACCESS_KEY`
- `R2_ACCOUNT_ID`
- `R2_BUCKET`

### Garage
Store files on Garage (self-hosted S3-compatible storage).

```toml
[filesystems.disks.garage]
driver = "garage"
key = "your-garage-key"
secret = "your-garage-secret"
endpoint = "https://s3.garage.localhost"
bucket = "my-bucket"
```

Environment variables:
- `GARAGE_ACCESS_KEY_ID`
- `GARAGE_SECRET_ACCESS_KEY`
- `GARAGE_ENDPOINT`
- `GARAGE_BUCKET`

## Usage

### Using the Facade (Recommended)

```rust
use crate::core::storage::Storage;

// Use default disk
async fn example() -> Result<(), StorageError> {
    // Store a file
    Storage::put("avatars/user.jpg", image_data).await?;
    
    // Retrieve a file
    let content = Storage::get("avatars/user.jpg").await?;
    
    // Get file URL
    let url = Storage::url("avatars/user.jpg").await?;
    
    // Check if file exists
    if Storage::exists("avatars/user.jpg").await? {
        println!("File exists!");
    }
    
    // Get file size
    let size = Storage::size("avatars/user.jpg").await?;
    
    // Copy a file
    Storage::copy("avatars/user.jpg", "avatars/user-backup.jpg").await?;
    
    // Move a file
    Storage::move("avatars/user.jpg", "avatars/renamed.jpg").await?;
    
    // Delete a file
    Storage::delete("avatars/user.jpg").await?;
    
    Ok(())
}
```

### Using Specific Disks

```rust
use crate::core::storage::Storage;

async fn example() -> Result<(), StorageError> {
    // Use S3
    let s3 = Storage::disk("s3")?;
    s3.put("backups/data.json", json_data).await?;
    
    // Use Cloudflare R2
    let r2 = Storage::disk("r2")?;
    r2.put("images/photo.jpg", image_data).await?;
    let url = r2.url("images/photo.jpg").await?;
    
    // Use Garage
    let garage = Storage::disk("garage")?;
    garage.put("documents/report.pdf", pdf_data).await?;
    
    // Use local public disk
    let public = Storage::disk("public")?;
    public.put("assets/logo.png", logo_data).await?;
    
    Ok(())
}
```

### Direct Driver Usage

```rust
use crate::core::storage::drivers::{LocalFilesystem, S3Filesystem};
use crate::core::storage::contracts::Filesystem;

async fn example() -> Result<(), StorageError> {
    // Create a local filesystem
    let local = LocalFilesystem::new("storage/uploads", Some("/uploads"));
    local.put("file.txt", "content").await?;
    
    // Create an S3 filesystem
    let s3 = S3Filesystem::new(
        "access-key",
        "secret-key",
        "us-east-1",
        "my-bucket",
        None,
        None,
    )?;
    s3.put("file.txt", "content").await?;
    
    // Create a Cloudflare R2 filesystem
    let r2 = S3Filesystem::cloudflare_r2(
        "access-key",
        "secret-key",
        "account-id",
        "my-bucket",
        Some("https://cdn.example.com".to_string()),
    )?;
    r2.put("file.txt", "content").await?;
    
    // Create a Garage filesystem
    let garage = S3Filesystem::garage(
        "access-key",
        "secret-key",
        "https://s3.garage.localhost",
        "my-bucket",
    )?;
    garage.put("file.txt", "content").await?;
    
    Ok(())
}
```

## Configuration

Set the default disk in `app/configs/filesystems.toml`:

```toml
[filesystems]
default = "local"  # or "s3", "r2", "garage", "public"
```

Or via environment variable:

```bash
FILESYSTEM_DISK=s3
```

## API Reference

All methods are async and return `Result<T, StorageError>`.

### Filesystem Trait

- `get(path: &str) -> Result<Vec<u8>, StorageError>` - Get file contents
- `put(path: &str, contents: impl AsRef<[u8]> + Send) -> Result<(), StorageError>` - Store a file
- `delete(path: &str) -> Result<(), StorageError>` - Delete a file
- `exists(path: &str) -> Result<bool, StorageError>` - Check if file exists
- `url(path: &str) -> Result<String, StorageError>` - Get file URL
- `size(path: &str) -> Result<u64, StorageError>` - Get file size in bytes
- `copy(from: &str, to: &str) -> Result<(), StorageError>` - Copy a file
- `move(from: &str, to: &str) -> Result<(), StorageError>` - Move a file

### Storage Facade

Same methods as `Filesystem` trait, but operate on the default disk:

```rust
Storage::get(path).await?
Storage::put(path, contents).await?
Storage::delete(path).await?
Storage::exists(path).await?
Storage::url(path).await?
Storage::size(path).await?
Storage::copy(from, to).await?
Storage::move(from, to).await?
```

Plus:

- `disk(name: &str) -> Result<Box<dyn Filesystem>, StorageError>` - Get a specific disk

## Error Handling

```rust
use crate::core::storage::{Storage, StorageError};

match Storage::get("file.txt").await {
    Ok(content) => println!("File content: {:?}", content),
    Err(StorageError::InvalidPath(path)) => eprintln!("Invalid path: {}", path),
    Err(StorageError::Io(e)) => eprintln!("IO error: {}", e),
    Err(StorageError::S3(e)) => eprintln!("S3 error: {}", e),
    Err(StorageError::Config(e)) => eprintln!("Config error: {}", e),
    Err(e) => eprintln!("Other error: {}", e),
}
```

## Testing

Run tests:

```bash
cargo test --package laxum --lib core::storage
```

## Security

- **Path Traversal Protection**: The local driver prevents access to files outside the configured root directory
- **Presigned URLs**: S3-compatible drivers generate presigned URLs for private files
- **Credentials**: Store credentials in environment variables, not in code

## Performance

- **S3 Copy**: Uses native S3 copy operation instead of download + upload
- **Async**: All operations are async for better performance
- **Connection Pooling**: S3 client reuses connections

## Examples

See the `examples/` directory for complete examples:

- `examples/storage_basic.rs` - Basic usage
- `examples/storage_s3.rs` - S3 usage
- `examples/storage_r2.rs` - Cloudflare R2 usage
- `examples/storage_garage.rs` - Garage usage
