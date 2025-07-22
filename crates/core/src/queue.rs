use tokio::sync::mpsc;

/// Fila com back-pressure (bounded).
pub fn new_queue<T>(cap: usize) -> (mpsc::Sender<T>, mpsc::Receiver<T>) {
    mpsc::channel(cap)
}