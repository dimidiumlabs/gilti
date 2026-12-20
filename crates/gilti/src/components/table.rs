// SPDX-FileCopyrightText: 2026 Nikolay Govorov
// SPDX-License-Identifier: BSD-3-Clause

use crate::styles::classes::table;
use maud::{Html, ToHtml};

/// The visual frame shared by repository listing tables.
pub enum TableFrame {
    List { nowrap: bool },
}

/// Visual behavior for a row in a [`TableFrame::List`].
pub enum RowStyle {
    Normal,
    Static,
    Highlighted,
    PreserveStripeOnHover,
}

/// A list row whose generated CSS class remains an implementation detail of the table component.
pub struct ListRow {
    pub style: RowStyle,
    pub content: Html,
}

impl ToHtml for ListRow {
    fn append_html_to(&self, output: &mut maud::Output) {
        let class = match self.style {
            RowStyle::Normal => None,
            RowStyle::Static => Some(table::STATIC_ROW),
            RowStyle::Highlighted => Some(table::HIGHLIGHTED_ROW),
            RowStyle::PreserveStripeOnHover => Some(table::PRESERVE_STRIPE_ON_HOVER),
        };
        output.push(maud::html_lazy! { tr class=[class] { (self.content) } });
    }
}

/// A shared column grid for separate but visually aligned data tables.
pub struct TableGrid {
    pub content: Html,
}

impl ToHtml for TableGrid {
    fn append_html_to(&self, output: &mut maud::Output) {
        output.push(maud::html_lazy! {
            div class=(table::GRID) { (&self.content) }
        });
    }
}

/// Domain-independent table frame for page-provided headers and rows.
pub struct DataTable<'a> {
    pub summary: Option<&'a str>,
    pub frame: TableFrame,
    pub content: Html,
}

impl ToHtml for DataTable<'_> {
    fn append_html_to(&self, output: &mut maud::Output) {
        let class = match self.frame {
            TableFrame::List { nowrap: true } => format!("{} {}", table::LIST, table::NOWRAP),
            TableFrame::List { nowrap: false } => table::LIST.to_owned(),
        };

        output.push(maud::html_lazy! {
            table summary=[self.summary] class=(class) {
                (self.content)
            }
        });
    }
}
