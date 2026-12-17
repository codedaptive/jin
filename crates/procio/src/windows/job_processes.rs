//! List live job members before terminating a completed run's children.
use super::job::Job;
use windows_sys::Win32::System::JobObjects::{
    JobObjectBasicProcessIdList, QueryInformationJobObject, JOBOBJECT_BASIC_PROCESS_ID_LIST,
};

impl Job {
    /// Grow the buffer until it includes every active process in the job.
    pub(crate) fn processes(&self) -> Vec<u32> {
        let mut buffer = vec![0usize; 16];
        loop {
            let info = buffer.as_mut_ptr().cast::<JOBOBJECT_BASIC_PROCESS_ID_LIST>();
            // SAFETY: the buffer is pointer-aligned, with room for the header and a variable pid array.
            let ok = unsafe {
                QueryInformationJobObject(
                    self.0, JobObjectBasicProcessIdList, info.cast(), std::mem::size_of_val(buffer.as_slice()) as u32,
                    std::ptr::null_mut(),
                )
            };
            if ok == 0 {
                if std::io::Error::last_os_error().raw_os_error() == Some(windows_sys::Win32::Foundation::ERROR_MORE_DATA as i32) {
                    buffer.resize(buffer.len() * 2, 0);
                    continue;
                }
                return Vec::new();
            }
            // SAFETY: a successful query filled the reported number of pointer-sized entries.
            let pids = unsafe {
                std::slice::from_raw_parts((*info).ProcessIdList.as_ptr(), (*info).NumberOfProcessIdsInList as usize)
            };
            return pids.iter().map(|&id| id as u32).collect();
        }
    }
}
