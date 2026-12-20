// SPDX-FileCopyrightText: 2026 Nikolay Govorov
// SPDX-License-Identifier: BSD-3-Clause

pub struct Query {
    pub period: gilti_git::stats::Period,
    pub code: &'static str,
    pub top: Option<usize>,
}

pub enum QueryError {
    BadRequest,
    NotFound,
}

impl Query {
    pub fn from_request(
        query: &crate::daemon::RequestQuery,
        browser: &crate::config::ConfigBrowser,
    ) -> Result<Self, QueryError> {
        let (period, code) = match query.value("GILTI_QUERY_PERIOD") {
            None | Some("w" | "week") => (gilti_git::stats::Period::Week, "w"),
            Some("m" | "month") => (gilti_git::stats::Period::Month, "m"),
            Some("q" | "quarter") => (gilti_git::stats::Period::Quarter, "q"),
            Some("y" | "year") => (gilti_git::stats::Period::Year, "y"),
            Some(_) => return Err(QueryError::NotFound),
        };
        let top = match query.value("GILTI_QUERY_OFFSET") {
            None | Some("0") => Some(browser.stats_default_authors),
            Some("-1") => None,
            Some(value) => Some(
                value
                    .parse::<usize>()
                    .ok()
                    .filter(|value| *value > 0)
                    .ok_or(QueryError::BadRequest)?,
            ),
        };
        Ok(Self { period, code, top })
    }
}

pub async fn serve(
    context: &super::shared::Context,
    route: crate::router::RepoRoute<()>,
    query: Query,
    method: axum::http::Method,
) -> axum::response::Response {
    if method != axum::http::Method::GET && method != axum::http::Method::HEAD {
        return super::method_not_allowed();
    }
    let repositories = std::sync::Arc::clone(&context.repositories);
    let name = route.repo;
    let model = tokio::task::spawn_blocking(move || {
        gilti_git::stats::Stats::load(repositories.as_path(), &name, query.period)
    })
    .await;
    let model = match model {
        Ok(Ok(model)) => model,
        Ok(Err(error)) => return super::error(error),
        Err(error) => return super::error(gilti_git::Error::Internal(error.to_string())),
    };
    let content = Page {
        model: &model,
        query: &query,
    }
    .to_html();
    super::shared::render_with_options(
        context,
        &model.repository,
        "HEAD",
        super::shared::Page::Stats,
        super::shared::RenderOptions {
            sidebar: Some(options_sidebar(&query, &context.browser)),
            ..Default::default()
        },
        content,
        &method,
    )
}
// SPDX-FileCopyrightText: 2026 Nikolay Govorov
// SPDX-License-Identifier: BSD-3-Clause

// Route-specific presentation for the repository page.

use maud::{Html, ToHtml, html};

use crate::styles::classes::stats;

struct Page<'a> {
    model: &'a gilti_git::stats::Stats,
    query: &'a crate::endpoints::stats::Query,
}
impl ToHtml for Page<'_> {
    fn append_html_to(&self, output: &mut maud::Output) {
        output.push(content(self.model, self.query));
    }
}

fn options_sidebar(
    query: &crate::endpoints::stats::Query,
    browser: &crate::config::ConfigBrowser,
) -> Html {
    html! {
        form method="get" aria-label="stat options" {
            strong { "stat options" }
            label for="stats-period" { "Period:" }
            select id="stats-period" name="period" {
                @for (code, name) in [("w","week"),("m","month"),("q","quarter"),("y","year")] {
                    option value=(code) selected[query.code == code] { (name) }
                }
            }
            label for="stats-authors" { "Authors:" }
            select id="stats-authors" name="ofs" {
                @for value in browser.stats_author_options.iter().copied().map(std::num::NonZeroUsize::get) {
                    option value=(value) selected[query.top == Some(value)] { (value) }
                }
                option value="-1" selected[query.top.is_none()] { "all" }
            }
            button type="submit" { "apply" }
        }
    }
}

pub fn content(model: &gilti_git::stats::Stats, query: &crate::endpoints::stats::Query) -> Html {
    let shown = query
        .top
        .unwrap_or(model.authors.len())
        .min(model.authors.len());
    html! { div {
        h2 { "Commits per author per " (query.period.name()) }
        table class=(stats::TABLE) {
            tr { th { "Author" } @for label in &model.labels { th { (label) } } th { "Total" } }
            @for author in &model.authors[..shown] {
                tr { td class=(stats::LEFT) { (&author.name) }
                    @for count in &author.counts { td { (count) } }
                    td class=(stats::SUM) { (author.total) }
                }
            }
            @if shown < model.authors.len() {
                @let others = &model.authors[shown..];
                tr { td class=(stats::LEFT) { "Others (" (others.len()) ")" }
                    @for index in 0..4 { td { (others.iter().map(|author| author.counts[index]).sum::<usize>()) } }
                    td class=(stats::SUM) { (others.iter().map(|author| author.total).sum::<usize>()) }
                }
            }
            tr { td class=(stats::TOTAL) { "Total" }
                @for total in &model.totals { td class=(stats::SUM) { (total) } }
                td class=(stats::SUM) { (model.totals.iter().sum::<usize>()) }
            }
        }
    } }
}
