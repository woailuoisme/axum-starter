use crate::core::storage::contracts::{Filesystem, StorageError};
use async_trait::async_trait;
use s3::creds::Credentials;
use s3::{Bucket, Region};

/// S3-compatible filesystem driver
/// Supports AWS S3, Garage, Cloudflare R2, `MinIO`, and other S3-compatible services
#[derive(Clone)]
pub struct S3Filesystem {
    bucket: Bucket,
    public_url: Option<String>,
}

impl S3Filesystem {
    /// Create a new S3 filesystem instance
    ///
    /// # Arguments
    /// * `access_key` - AWS access key ID or equivalent
    /// * `secret_key` - AWS secret access key or equivalent
    /// * `region` - AWS region (e.g., "us-east-1") or custom region name
    /// * `bucket_name` - S3 bucket name
    /// * `endpoint` - Optional custom endpoint (for Garage, R2, `MinIO`, etc.)
    /// * `public_url` - Optional public URL prefix for generating file URLs
    ///
    /// # Examples
    ///
    /// AWS S3:
    /// ```ignore
    /// S3Filesystem::new("key", "secret", "us-east-1", "my-bucket", None, None)
    /// ```
    ///
    /// Cloudflare R2:
    /// ```ignore
    /// S3Filesystem::new(
    ///     "key",
    ///     "secret",
    ///     "auto",
    ///     "my-bucket",
    ///     Some("https://account-id.r2.cloudflarestorage.com"),
    ///     Some("https://pub-domain.com")
    /// )
    /// ```
    ///
    /// Garage:
    /// ```ignore
    /// S3Filesystem::new(
    ///     "key",
    ///     "secret",
    ///     "garage",
    ///     "my-bucket",
    ///     Some("https://s3.garage.localhost"),
    ///     None
    /// )
    /// ```
    pub fn new(
        access_key: impl Into<String>,
        secret_key: impl Into<String>,
        region: impl Into<String>,
        bucket_name: impl Into<String>,
        endpoint: Option<String>,
        public_url: Option<String>,
    ) -> Result<Self, StorageError> {
        let credentials = Credentials::new(
            Some(&access_key.into()),
            Some(&secret_key.into()),
            None,
            None,
            None,
        )
        .map_err(|e| StorageError::Config(format!("Invalid S3 credentials: {e}")))?;

        let region_str = region.into();
        let bucket_name = bucket_name.into();

        let region = if let Some(endpoint_url) = endpoint {
            // Custom endpoint (Garage, R2, MinIO, etc.)
            Region::Custom {
                region: region_str,
                endpoint: endpoint_url,
            }
        } else {
            // Standard AWS region
            region_str
                .parse()
                .map_err(|e| StorageError::Config(format!("Invalid AWS region: {e}")))?
        };

        let bucket = *Bucket::new(&bucket_name, region, credentials)
            .map_err(|e| StorageError::S3(format!("Failed to create S3 bucket: {e}")))?
            .with_path_style();

        Ok(Self { bucket, public_url })
    }

    /// Create an S3 filesystem for Cloudflare R2
    ///
    /// # Arguments
    /// * `access_key` - R2 access key ID
    /// * `secret_key` - R2 secret access key
    /// * `account_id` - Cloudflare account ID
    /// * `bucket_name` - R2 bucket name
    /// * `public_url` - Optional custom domain for public URLs
    pub fn cloudflare_r2(
        access_key: impl Into<String>,
        secret_key: impl Into<String>,
        account_id: impl Into<String>,
        bucket_name: impl Into<String>,
        public_url: Option<String>,
    ) -> Result<Self, StorageError> {
        let account_id = account_id.into();
        let endpoint = format!("https://{account_id}.r2.cloudflarestorage.com");

        Self::new(
            access_key,
            secret_key,
            "auto",
            bucket_name,
            Some(endpoint),
            public_url,
        )
    }

    /// Create an S3 filesystem for Garage
    ///
    /// # Arguments
    /// * `access_key` - Garage access key
    /// * `secret_key` - Garage secret key
    /// * `endpoint` - Garage S3 API endpoint
    /// * `bucket_name` - Garage bucket name
    pub fn garage(
        access_key: impl Into<String>,
        secret_key: impl Into<String>,
        endpoint: impl Into<String>,
        bucket_name: impl Into<String>,
    ) -> Result<Self, StorageError> {
        Self::new(
            access_key,
            secret_key,
            "garage",
            bucket_name,
            Some(endpoint.into()),
            None,
        )
    }
}

#[async_trait]
impl Filesystem for S3Filesystem {
    async fn get(&self, path: &str) -> Result<Vec<u8>, StorageError> {
        let path = path.trim_start_matches('/');
        let response = self
            .bucket
            .get_object(path)
            .await
            .map_err(|e| StorageError::S3(format!("Failed to get object: {e}")))?;

        Ok(response.bytes().to_vec())
    }

    async fn put(&self, path: &str, contents: &[u8]) -> Result<(), StorageError> {
        let path = path.trim_start_matches('/');
        self.bucket
            .put_object(path, contents)
            .await
            .map_err(|e| StorageError::S3(format!("Failed to put object: {e}")))?;

        Ok(())
    }

    async fn delete(&self, path: &str) -> Result<(), StorageError> {
        let path = path.trim_start_matches('/');
        self.bucket
            .delete_object(path)
            .await
            .map_err(|e| StorageError::S3(format!("Failed to delete object: {e}")))?;

        Ok(())
    }

    async fn exists(&self, path: &str) -> Result<bool, StorageError> {
        let path = path.trim_start_matches('/');
        match self.bucket.head_object(path).await {
            Ok(_) => Ok(true),
            Err(s3::error::S3Error::HttpFailWithBody(404, _)) => Ok(false),
            Err(e) => Err(StorageError::S3(format!("Failed to check existence: {e}"))),
        }
    }

    async fn url(&self, path: &str) -> Result<String, StorageError> {
        let path = path.trim_start_matches('/');

        if let Some(public_url) = &self.public_url {
            Ok(format!("{}/{path}", public_url.trim_end_matches('/')))
        } else {
            // Generate presigned URL (valid for 1 hour)
            let url = self
                .bucket
                .presign_get(path, 3600, None)
                .await
                .map_err(|e| StorageError::S3(format!("Failed to generate presigned URL: {e}")))?;
            Ok(url)
        }
    }

    async fn size(&self, path: &str) -> Result<u64, StorageError> {
        let path = path.trim_start_matches('/');
        let (head, _code) = self
            .bucket
            .head_object(path)
            .await
            .map_err(|e| StorageError::S3(format!("Failed to get object metadata: {e}")))?;

        head.content_length
            .ok_or_else(|| StorageError::S3("Content-Length header missing".to_string()))
            .map(i64::cast_unsigned)
    }

    async fn copy(&self, from: &str, to: &str) -> Result<(), StorageError> {
        let from = from.trim_start_matches('/');
        let to = to.trim_start_matches('/');

        // S3 native copy operation (more efficient than get + put)
        self.bucket
            .copy_object_internal(from, to)
            .await
            .map_err(|e| StorageError::S3(format!("Failed to copy object: {e}")))?;

        Ok(())
    }

    async fn files(&self, directory: Option<&str>) -> Result<Vec<String>, StorageError> {
        let prefix = directory.map(|d| d.trim_start_matches('/').trim_end_matches('/'));
        let results = self
            .bucket
            .list(prefix.unwrap_or("").to_string(), Some("/".to_string()))
            .await
            .map_err(|e| StorageError::S3(format!("Failed to list files: {e}")))?;

        let mut files = Vec::new();
        for result in results {
            for object in result.contents {
                files.push(object.key);
            }
        }

        Ok(files)
    }

    async fn all_files(&self, directory: Option<&str>) -> Result<Vec<String>, StorageError> {
        let prefix = directory.map(|d| d.trim_start_matches('/').trim_end_matches('/'));
        let results = self
            .bucket
            .list(prefix.unwrap_or("").to_string(), None)
            .await
            .map_err(|e| StorageError::S3(format!("Failed to list all files: {e}")))?;

        let mut files = Vec::new();
        for result in results {
            for object in result.contents {
                files.push(object.key);
            }
        }

        Ok(files)
    }

    async fn directories(&self, directory: Option<&str>) -> Result<Vec<String>, StorageError> {
        let prefix = directory.map(|d| d.trim_start_matches('/').trim_end_matches('/'));
        let results = self
            .bucket
            .list(prefix.unwrap_or("").to_string(), Some("/".to_string()))
            .await
            .map_err(|e| StorageError::S3(format!("Failed to list directories: {e}")))?;

        let mut dirs = Vec::new();
        for result in results {
            for prefix in result.common_prefixes.unwrap_or_default() {
                dirs.push(prefix.prefix);
            }
        }

        Ok(dirs)
    }

    async fn all_directories(&self, _directory: Option<&str>) -> Result<Vec<String>, StorageError> {
        // S3 doesn't have real directories, return empty
        Ok(Vec::new())
    }

    async fn make_directory(&self, _path: &str) -> Result<(), StorageError> {
        // S3 doesn't have real directories, this is a no-op
        Ok(())
    }

    async fn delete_directory(&self, path: &str) -> Result<(), StorageError> {
        let prefix = path.trim_start_matches('/').trim_end_matches('/');
        let files = self.all_files(Some(prefix)).await?;

        for file in files {
            self.delete(&file).await?;
        }

        Ok(())
    }

    async fn last_modified(&self, path: &str) -> Result<u64, StorageError> {
        let path = path.trim_start_matches('/');
        let (head, _code) = self
            .bucket
            .head_object(path)
            .await
            .map_err(|e| StorageError::S3(format!("Failed to get object metadata: {e}")))?;

        head.last_modified
            .and_then(|lm| chrono::DateTime::parse_from_rfc2822(&lm).ok())
            .map(|dt| dt.timestamp().cast_unsigned())
            .ok_or_else(|| StorageError::S3("Last-Modified header missing or invalid".to_string()))
    }

    async fn temporary_url(
        &self,
        path: &str,
        expires_in_seconds: u32,
    ) -> Result<String, StorageError> {
        let path = path.trim_start_matches('/');
        let url = self
            .bucket
            .presign_get(path, expires_in_seconds, None)
            .await
            .map_err(|e| StorageError::S3(format!("Failed to generate presigned URL: {e}")))?;
        Ok(url)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_s3_filesystem() {
        let result = S3Filesystem::new(
            "test-key",
            "test-secret",
            "us-east-1",
            "test-bucket",
            None,
            None,
        );
        assert!(result.is_ok());
    }

    #[test]
    fn creates_cloudflare_r2_filesystem() {
        let result = S3Filesystem::cloudflare_r2(
            "test-key",
            "test-secret",
            "account-id",
            "test-bucket",
            Some("https://cdn.example.com".to_string()),
        );
        assert!(result.is_ok());
    }

    #[test]
    fn creates_garage_filesystem() {
        let result = S3Filesystem::garage(
            "test-key",
            "test-secret",
            "https://s3.garage.localhost",
            "test-bucket",
        );
        assert!(result.is_ok());
    }
}
