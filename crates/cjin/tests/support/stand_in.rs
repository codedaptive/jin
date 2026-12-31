use super::ScratchTing;

impl ScratchTing {
    #[allow(dead_code)]
    pub fn stand_in() -> Self {
        let mut ting = Self::new();
        ting.write_wrapper("#!/bin/sh\nexit 2\n", "@echo off\r\nexit /b 2\r\n");
        ting.stand_in = true;
        ting
    }
}
