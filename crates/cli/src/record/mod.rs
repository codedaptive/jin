//! record: one run turned into what it leaves: the check `ccjin run -- <command>` runs, the check's definition as a
//! receipt holds it, the receipt and run output from a run and what the machine said of it, the check's report
//! from a receipt, and its share of the tokens-saved count. It runs nothing and reads nothing from the disk: the run's
//! log part and build time come in `RunInputs`, from the copy of the log the store staged, and a package cover's paths
//! come to `full_receipt_from_run` already worked out.
mod adhoc_check;
mod against;
mod agreement;
mod claim_number;
mod definition_json;
mod full_receipt_from_run;
mod receipt_from_run;
mod report_from_run;
mod run_count_of;
mod run_inputs;
mod run_output_from;
mod sealed_run;
mod skipped_names;

pub use adhoc_check::adhoc_check;
pub use against::Against;
pub use agreement::agreement;
pub use claim_number::claim_number;
pub use definition_json::definition_json;
pub use full_receipt_from_run::full_receipt_from_run;
pub use receipt_from_run::receipt_from_run;
pub use report_from_run::report_from_run;
pub use run_count_of::run_count_of;
pub use run_inputs::RunInputs;
pub use run_output_from::run_output_from;
pub use sealed_run::SealedRun;

#[cfg(test)]
mod fixture_check;
#[cfg(test)]
mod fixture_receipt;

#[cfg(test)]
mod adhoc_check_tests;
#[cfg(test)]
mod agreement_tests;
#[cfg(test)]
mod claim_number_tests;
#[cfg(test)]
mod definition_json_tests;
#[cfg(test)]
mod full_receipt_from_run_tests;
#[cfg(test)]
mod receipt_from_run_tests;
#[cfg(test)]
mod report_from_run_tests;
#[cfg(test)]
mod run_count_of_tests;
#[cfg(test)]
mod run_output_from_tests;
#[cfg(test)]
mod skipped_names_tests;
