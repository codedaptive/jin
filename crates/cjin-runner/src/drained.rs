pub struct Drained {
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
    pub held: bool,
    pub holders: Vec<procio::Holder>,
}
