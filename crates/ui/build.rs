// SPDX-FileCopyrightText: 2026 Nikolay Govorov
// SPDX-License-Identifier: BSD-3-Clause

fn main() {
    gilti_ui_build::build("FOUNDATION", &["src/styles"], &["src/assets"])
        .expect("failed to compile shared UI assets");
}
