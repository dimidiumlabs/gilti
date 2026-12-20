// SPDX-FileCopyrightText: 2026 Nikolay Govorov
// SPDX-License-Identifier: BSD-3-Clause

use maud::{Html, ToHtml};

use crate::styles::classes::key_value;

pub struct KeyValue<'a> {
    pub key: &'a str,
    pub value: Html,
}

pub struct KeyValueList<'a> {
    pub label: &'a str,
    pub items: Vec<KeyValue<'a>>,
}

impl ToHtml for KeyValueList<'_> {
    fn append_html_to(&self, output: &mut maud::Output) {
        output.push(maud::html_lazy! {
            dl class=(key_value::ROOT) aria-label=(self.label) {
                @for item in &self.items {
                    dt { (item.key) }
                    dd { (&item.value) }
                }
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use maud::{ToHtml, html};

    use super::{KeyValue, KeyValueList};

    #[test]
    fn renders_a_semantic_definition_list() {
        let rendered = KeyValueList {
            label: "object info",
            items: vec![KeyValue {
                key: "object",
                value: html! { code { "abc123" } },
            }],
        }
        .to_html()
        .into_string();

        assert!(rendered.starts_with("<dl "));
        assert!(rendered.contains("<dt>object</dt><dd><code>abc123</code></dd>"));
        assert!(!rendered.contains("<table"));
    }
}
