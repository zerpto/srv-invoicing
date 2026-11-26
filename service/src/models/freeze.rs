/// What starting to post a draft did.
#[derive(Debug)]
pub enum Freeze<M> {
    /// Nothing to book (a total of zero): the document is posted already.
    Booked(M),
    /// The draft is locked for posting with what it will book; it can no
    /// longer be edited, and posting it again books the same entry.
    Frozen(M),
}
