pub trait Runtime {
    fn spawn<Fut>(&self, fut: Fut)
    where
        Fut: std::future::Future<Output = ()> + Send + 'static;
}

#[cfg(feature = "async-runtime")]
pub mod tokio;

#[cfg(feature = "fiber")]
pub mod fiber;
