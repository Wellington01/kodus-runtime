use super::Runtime;

pub struct TokioRuntime;

impl Runtime for TokioRuntime {
    fn spawn<Fut>(&self, fut: Fut)
    where
        Fut: std::future::Future<Output = ()> + Send + 'static,
    {
        tokio::spawn(fut);
    }
}
