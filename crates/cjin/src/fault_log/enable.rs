pub(crate) fn enable() {
    super::ENABLED.store(true, std::sync::atomic::Ordering::Relaxed);
}
