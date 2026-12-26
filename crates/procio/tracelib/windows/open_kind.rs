const GENERIC_WRITE_OR_WRITE_DATA_OR_APPEND_DATA: u32 = 0x4000_0006;
const READ_ATTRIBUTES_OR_READ_EA_OR_READ_CONTROL_OR_SYNCHRONIZE: u32 = 0x0012_0088;

pub fn open_kind(success: bool, created: bool, exclusive: bool, access: u32, folder: bool) -> &'static str {
    match (success, created) {
        (true, true) => "create",
        (true, false) if access & GENERIC_WRITE_OR_WRITE_DATA_OR_APPEND_DATA != 0 => "write",
        (false, _) if exclusive => "probe",
        _ if access & !READ_ATTRIBUTES_OR_READ_EA_OR_READ_CONTROL_OR_SYNCHRONIZE == 0 => "probe",
        _ if folder => "list",
        _ => "path",
    }
}
