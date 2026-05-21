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
