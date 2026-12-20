// SPDX-FileCopyrightText: 2026 Nikolay Govorov
// SPDX-License-Identifier: BSD-3-Clause

use maud::{ToHtml, html};

use super::{
    relative_time::RelativeTime,
    table::{DataTable, ListRow, RowStyle, TableFrame},
};
use crate::styles::classes::refs_table;

pub struct BranchesTable<'a> {
    pub repository_url: &'a str,
    pub branches: &'a [gilti_git::refs::Branch],
    pub nowrap: bool,
}

impl ToHtml for BranchesTable<'_> {
    fn append_html_to(&self, output: &mut maud::Output) {
        output.push(maud::html_lazy! {
            (DataTable {
                summary: Some("branches"),
                frame: TableFrame::List { nowrap: self.nowrap },
                content: html! {
                    (ListRow { style: RowStyle::Static, content: html! {
                        th class=(refs_table::LEFT) { "Branch" }
                        th class=(refs_table::LEFT) { "Commit message" }
                        th class=(refs_table::LEFT) { "Author" }
                        th class=(refs_table::LEFT) { "Age" }
                    } })
                    @for branch in self.branches {
                        @let revision = crate::urls::encode_path(&branch.reference);
                        tr {
                            td { a href=(format!("{}/+/{revision}/+/log", self.repository_url)) { (&branch.name) } }
                            td { a href=(format!("{}/+/{revision}", self.repository_url)) { (&branch.subject) } }
                            td { (&branch.author) }
                            td { (RelativeTime { timestamp: branch.timestamp }) }
                        }
                    }
                },
            })
        });
    }
}

pub struct TagsTable<'a> {
    pub repository_url: &'a str,
    pub tags: &'a [gilti_git::refs::Tag],
    pub archive_formats: &'a [gilti_git::archive::Format],
    pub nowrap: bool,
}

impl ToHtml for TagsTable<'_> {
    fn append_html_to(&self, output: &mut maud::Output) {
        output.push(maud::html_lazy! {
            (DataTable {
                summary: Some("tags"),
                frame: TableFrame::List { nowrap: self.nowrap },
                content: html! {
                    (ListRow { style: RowStyle::Static, content: html! {
                        th class=(refs_table::LEFT) { "Tag" }
                        th class=(refs_table::LEFT) { "Download" }
                        th class=(refs_table::LEFT) { "Author" }
                        th class=(refs_table::LEFT) colspan="2" { "Age" }
                    } })
                    @for tag in self.tags {
                        @let revision = crate::urls::encode_path(&tag.reference);
                        tr {
                            td { a href=(format!("{}/+/{revision}", self.repository_url)) { (&tag.name) } }
                            td {
                                @if tag.downloadable && self.archive_formats.is_empty() {
                                    "—"
                                } @else if tag.downloadable {
                                    @for (index, format) in self.archive_formats.iter().enumerate() {
                                        @if index > 0 { "  " }
                                        a href=(format!("{}/+/{revision}/+/archive?format={format}", self.repository_url)) { (format) }
                                    }
                                } @else {
                                    a href=(format!("{}/+/object/{}", self.repository_url, tag.target)) { (&tag.target) }
                                }
                            }
                            td { (&tag.author) }
                            td colspan="2" { (RelativeTime { timestamp: tag.timestamp }) }
                        }
                    }
                },
            })
        });
    }
}
