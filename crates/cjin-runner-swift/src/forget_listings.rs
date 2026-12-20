use crate::Swift;

impl Swift<'_> {
    pub(crate) fn forget_listings(&self) {
        self.listings.lock().unwrap_or_else(|e| e.into_inner()).clear();
        self.covers.lock().unwrap_or_else(|e| e.into_inner()).clear();
        self.placed.lock().unwrap_or_else(|e| e.into_inner()).clear();
    }
}
