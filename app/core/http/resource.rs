//! HTTP 响应资源转换
//! 定义了 `JsonResource` 特征，用于将系统内部的实体模型转换为对客户端更友好的 API 响应数据结构

// app/core/resource.rs

/// Trait to transform internal models to API resource representations.
pub trait JsonResource: serde::Serialize {
    type Source;

    /// Create a resource from a single source model.
    fn make(source: Self::Source) -> Self;

    /// Create a collection of resources from a vector of source models.
    fn collection(sources: Vec<Self::Source>) -> Vec<Self>
    where
        Self: Sized,
    {
        sources.into_iter().map(Self::make).collect()
    }
}
