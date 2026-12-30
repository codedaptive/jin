mod reads;
mod write;
mod writes;

pub(crate) enum BuildRecord<'a> {
    Reads { unit: &'a str, artifact: &'a str, reads: String, stamp: Option<String> },
    Writes { unit: &'a str, files: String },
}
