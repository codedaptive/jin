use cjin_cases::ToolFault;
use cjin_runner::MetFault;
use cjin_tracer::Traced;

pub fn no_temp_folder(run: &Traced) -> Option<MetFault> {
    let failure = run.no_temp_folder.as_ref()?;
    let error = std::io::Error::new(failure.kind, failure.message.clone());
    let (fault, cause) = ToolFault::no_temp_folder(&failure.folder, &error);
    Some(MetFault { fault, cause, met: failure.met })
}
