use crate::calls::live_holders::LiveHolders;

impl LiveHolders {
    pub(super) fn calls_only(&self) -> LiveHolders {
        LiveHolders { calls: self.calls.clone(), ..LiveHolders::default() }
    }
}
