# SPDX-FileCopyrightText: 2026 Nikolay Govorov
# SPDX-License-Identifier: BSD-3-Clause

"""Run the Cargo asset compiler with a real source tree, not runfiles symlinks."""

load("@rules_rs//rs:rust_binary.bzl", "rust_binary")

def _assets_impl(ctx):
    out = ctx.actions.declare_directory(ctx.label.name)
    env = {"OUT_DIR": out.path}
    if ctx.file.license_report:
        env["GILTI_LICENSES_JSON"] = ctx.file.license_report.path
    ctx.actions.run_shell(
        inputs = ctx.files.srcs + ctx.files.license_report,
        tools = [ctx.executable.compiler],
        outputs = [out],
        env = env,
        arguments = [ctx.executable.compiler.path, ctx.label.package] + [f.path for f in ctx.files.srcs],
        command = """
set -eu
compiler=$1
package=$2
shift 2
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
cp -L --parents "$@" "$stage"
CARGO_MANIFEST_DIR="$stage/$package" "$compiler"
""",
        mnemonic = "GiltiAssets",
    )
    return [DefaultInfo(files = depset([out]))]

_assets = rule(
    implementation = _assets_impl,
    attrs = {
        "compiler": attr.label(cfg = "exec", executable = True, mandatory = True),
        "license_report": attr.label(allow_single_file = True),
        "srcs": attr.label_list(allow_files = True),
    },
)

def ui_assets(name, srcs, deps, license_report = None, lint_config = None):
    """Stage inputs for build.rs, which rejects symlinks below src/.

    Args:
        name: Build script target.
        srcs: Asset files relative to the crate root.
        deps: Cargo build dependencies.
        license_report: Optional target-specific license report to embed.
        lint_config: Cargo lint settings for build.rs.
    """
    rust_binary(
        name = name + "_compiler",
        srcs = ["build.rs"],
        lint_config = lint_config,
        deps = deps,
    )
    _assets(
        name = name,
        srcs = srcs,
        compiler = ":" + name + "_compiler",
        license_report = license_report,
    )
