use super::Runtime;
use may::coroutine;

pub struct FiberRuntime;

impl Runtime for FiberRuntime {
    fn spawn<Fut>(&self, fut: Fut)
    where
        Fut: std::future::Future<Output = ()> + Send + 'static,
    {
        coroutine::spawn(|| futures::executor::block_on(fut));
    }
}
