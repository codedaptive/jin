use crate::Ended;

pub(crate) fn too_late() -> Option<Ended> {
    let (limit, bounded) = crate::build_limit();
    let stopped = crate::stop_requested();
    (stopped || (bounded && limit.is_zero())).then(|| Ended {
        status: None, stdout: String::new(), stderr: String::new(), limit, bounded, held: false, stopped,
    })
}
