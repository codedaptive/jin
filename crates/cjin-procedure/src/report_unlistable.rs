use crate::listing_cut::ListingCut;
use crate::listing_stop::listing_stop;
use crate::prove::Run;
use crate::unlistable_finding::unlistable_finding;
use crate::walk_stops::walk_stops;
use cjin_report::Report;
use std::collections::{BTreeMap, BTreeSet};

impl Run<'_> {
    pub(crate) fn report_unlistable(&mut self, nodes: &[(String, Vec<String>)], report: &mut Report) -> Result<(), cjin_runner::RunFault> {
        self.unlistable_nodes = self.listing_failures(nodes.iter().map(|(id, _)| id.as_str()))?;
        if self.listing_cut.end.is_some() {
            retain_met(&mut self.unlistable_nodes, &mut self.blocked_nodes, &self.listing_cut.visited);
        } else if !self.unlistable_nodes.is_empty() {
            let ids: Vec<_> = nodes.iter().map(|(id, _)| id.as_str()).collect();
            for (id, source, why) in walk_stops(&ids, &self.unlistable_nodes, &self.listing_cut.visited) {
                listing_stop(report, unlistable_finding(&id, &source, &why));
            }
        }
        let mut lines = Vec::new();
        let mut named = BTreeSet::new();
        for (id, _) in nodes {
            let Some(sources) = self.unlistable_nodes.get(id) else { continue };
            if self.listing_cut.end.is_some() {
                for (source, why) in sources {
                    lines.push((source.as_str(), unlistable_finding(id, source, why)));
                }
                continue;
            }
            Self::block_listings(&mut self.blocked_nodes, &mut named, id, sources, report);
        }
        if !lines.is_empty() {
            name_cut_stops(&mut self.listing_cut, lines, report);
        }
        self.report_holds(report, true)
    }
}

fn retain_met(
    failures: &mut BTreeMap<String, Vec<(String, String)>>, blocked: &mut BTreeMap<String, String>, visited: &[String],
) {
    failures.retain(|id, sources| {
        if let Some((source, _)) = sources.first() {
            blocked.entry(id.clone()).or_insert_with(|| source.clone());
        }
        sources.retain(|(source, _)| visited.contains(source));
        !sources.is_empty()
    });
}

fn name_cut_stops(cut: &mut ListingCut, mut lines: Vec<(&str, String)>, report: &mut Report) {
    let mut named = BTreeSet::new();
    lines.retain(|(source, _)| named.insert(*source));
    let rank = |source: &str| cut.visited.iter().position(|root| root == source).unwrap_or(cut.visited.len());
    lines.sort_by_cached_key(|(source, _)| rank(source));
    if let Some(source) = cut.fatal_source.as_ref().or(cut.picked_source.as_ref()) {
        let fatal = rank(source);
        let before = lines.partition_point(|(root, _)| rank(root) < fatal);
        if before == 0 {
            for (_, line) in lines {
                report.add_finding(line);
            }
            return;
        }
        for (_, line) in lines.drain(..before) {
            listing_stop(report, line);
        }
        if !cut.stops.is_empty() {
            let fatal = cut.stops.remove(0);
            report.add_finding(fatal.strip_prefix("1:").unwrap_or(&fatal).to_owned());
        }
    }
    for (_, line) in lines {
        listing_stop(report, line);
    }
    for stop in cut.stops.drain(..) {
        report.add_finding(stop.strip_prefix("1:").unwrap_or(&stop).to_owned());
    }
}

#[cfg(test)]
#[path = "report_unlistable_tests.rs"]
mod tests;
