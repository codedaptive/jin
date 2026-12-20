use crate::Swift;

impl Swift<'_> {
    pub(crate) fn forget_listings(&self) {
        self.packages.lock().unwrap_or_else(|e| e.into_inner()).clear();
        self.unplaced_holders.lock().unwrap_or_else(|e| e.into_inner()).clear();
        self.listings.lock().unwrap_or_else(|e| e.into_inner()).clear();
        self.built.lock().unwrap_or_else(|e| e.into_inner()).clear();
        self.covers.lock().unwrap_or_else(|e| e.into_inner()).clear();
        self.placed.lock().unwrap_or_else(|e| e.into_inner()).clear();
    }
}
