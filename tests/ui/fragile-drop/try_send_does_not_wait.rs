// The non-blocking send is the shape this rule is asking for: it gives up rather than
// parking the thread that is dropping the value.
struct Notifier {
    tx: Sender<Event>,
}

impl Drop for Notifier {
    fn drop(&mut self) {
        let _ = self.tx.try_send(Event::Closed);
    }
}
