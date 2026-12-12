use std::io::BufRead;

use crate::text::RunLog;
use crate::TestTime;

pub(crate) type ReadTimes = fn(&RunLog<'_>, Option<Box<dyn BufRead + '_>>) -> Vec<TestTime>;
