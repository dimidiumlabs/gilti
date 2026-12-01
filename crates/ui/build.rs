// SPDX-FileCopyrightText: 2026 Nikolay Govorov
// SPDX-License-Identifier: Apache-2.0

fn main() {
    gilti_ui_build::build("FOUNDATION", &["src/styles"], &["src/assets"])
        .expect("failed to compile shared UI assets");
}
