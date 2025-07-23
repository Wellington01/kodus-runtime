use tokio::sync::mpsc;
pub type Event = Vec<u8>;

pub fn new_queue(cap: usize) -> (mpsc::Sender<Event>, mpsc::Receiver<Event>) {
    mpsc::channel(cap)
}
