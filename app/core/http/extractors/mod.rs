//! HTTP 请求参数提取器模块入口
//! 暴露针对 JSON body 和 URL 路径参数的自定义提取器

pub mod json;
pub mod path;

pub use json::JsonExtractor;
pub use path::PathExtractor;
