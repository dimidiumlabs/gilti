# SPDX-FileCopyrightText: 2026 Nikolay Govorov
# SPDX-License-Identifier: BSD-3-Clause

"""Build a binary for each supported Linux platform."""

TARGETS = {
    "amd64": "x86_64-unknown-linux-musl",
    "arm64": "aarch64-unknown-linux-musl",
    "riscv64": "riscv64gc-unknown-linux-musl",
}

def _platforms_impl(_settings, _attr):
    return {
        arch: {"//command_line_option:platforms": ["@rules_rs//rs/platforms:" + triple]}
        for arch, triple in TARGETS.items()
    }

_platforms = transition(
    implementation = _platforms_impl,
    inputs = [],
    outputs = ["//command_line_option:platforms"],
)

def _crossbinary_impl(ctx):
    files = []
    for arch, target in ctx.split_attr.binary.items():
        out = ctx.actions.declare_file(target.label.name + "-linux-" + arch)
        ctx.actions.symlink(output = out, target_file = target.files_to_run.executable, is_executable = True)
        files.append(out)
    return [DefaultInfo(files = depset(files))]

crossbinary = rule(
    implementation = _crossbinary_impl,
    attrs = {
        "binary": attr.label(cfg = _platforms, mandatory = True),
        "_allowlist_function_transition": attr.label(default = "@bazel_tools//tools/allowlists/function_transition_allowlist"),
    },
)
