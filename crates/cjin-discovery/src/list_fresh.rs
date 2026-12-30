use crate::bounded_listing::bounded_listing;
use crate::fresh_listing::fresh_listing;
use crate::keep_listing::keep_listing;
use crate::tool_listing::ToolListing;
use crate::uncollected_look::UncollectedLook;
use crate::{Refused, UncollectedFile};
use cjin_cases::TestCase;
use cjin_rows::{read_name, written_name, Row, LIST, UNREADABLE, WT};
use cjin_runner::{Discovery, ListingError, Runner, StopKind, Uncollected};
use std::time::{Instant, SystemTime};

pub(crate) fn list_fresh(
    look: &UncollectedLook<'_>, failed: Option<&str>, tool: &dyn Runner, refused: &mut Refused,
    tests: &mut Vec<TestCase>, relisted: &mut Vec<String>, scan_stop: &dyn Fn() -> Option<StopKind>,
) -> Result<Option<(Vec<String>, Vec<String>)>, String> {
    let UncollectedLook { root, runner, source, db, .. } = *look;
    let mut made = ToolListing::default();
    let mut folders = Vec::new();
    let list = || {
        if let Some(rows) = db.listing_rows {
            folders = listing_folders(root, rows);
        }
        match failed {
            Some(text) => Err(Box::new(ListingError::Fatal(text.to_owned()))),
            None => made.list(tool, runner, root).map_err(Box::new),
        }
    };
    let Some((started, listed)) = fresh_listing(refused, source, list) else { return Ok(None) };
    let ended = (Instant::now(), SystemTime::now());
    db.note_listing_end(ended.0);
    let evidence = std::mem::take(&mut made.evidence);
    if let Err(kind) = db.open_listing_draft(
        source, started, ended, folders, (made.reads(&listed), evidence), scan_stop, || tool.take_listing_build_records(root),
    ) {
        refused.record_stop(source.to_owned(), cjin_runner::stop_text(kind, "the next listing link check"), kind);
        return Ok(None);
    }
    let mut found = match listed {
        Ok(found) => found,
        Err(error) => {
            tests.extend(refused.refuse_listing(
                *error, runner, look.configured, root, tool, db, look.current, look.picked,
            )?);
            return Ok(Some(Default::default()));
        }
    };
    refused.roles.insert(source.to_owned(), std::mem::take(&mut found.roles));
    if !carry_uncollected(look, &mut found, made.named, refused) {
        let key = keep_listing(db, source, &found, &made.test_files)?;
        refused.inventory_keys.insert(source.to_owned(), key);
        relisted.push(source.to_owned());
    }
    Ok(Some((found.tests, found.ignored)))
}

fn listing_folders(root: &str, rows: &dyn cjin_rows::RowSource) -> Vec<Row> {
    let mut folders = rows.list_rows(root);
    folders.retain(|row| row.kind == LIST && read_name(&row.name).is_some_and(|path| cjin_cases::path_within(root, path)));
    if !folders.iter().any(|row| row.name == written_name(root)) {
        folders.push(rows.now(LIST, written_name(root)));
    }
    folders
}

fn carry_uncollected(
    look: &UncollectedLook<'_>, found: &mut Discovery, named: Vec<Uncollected>, refused: &mut Refused,
) -> bool {
    let UncollectedLook { runner, root, .. } = *look;
    let carried_readable = named.iter().any(|file| !file.unreadable);
    for Uncollected { path, output, unreadable } in named {
        if unreadable {
            found.rows.retain(|row| row.kind != WT || row.name != path);
            found.rows.push(Row::new(WT, path.clone(), UNREADABLE));
            refused.unreadable.push(path);
        } else {
            refused.uncollected.push(UncollectedFile {
                source: look.source.to_owned(),
                stranded: Vec::new(),
                root: root.to_owned(), tool: runner.kind.clone(), path, output: bounded_listing(&output),
            });
        }
    }
    carried_readable
}
