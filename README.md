# Gilti — a tiny Git server in a box

Gilti is a tiny web UI for Git that can function as either a read-only showcase
or a Git SSH server by integrating with the system's `sshd`. It is designed for
open-source projects and small teams that want to break free from major hosting
platforms but aren't ready to host complex services like Forgejo.

> Gilti is a young project. Mirror your repositories and create backups.

The configuration, HTTP server, UI, and frontend build support live in this
workspace (`crates/config`, `crates/server`, `crates/ui`, and `crates/ui-build`).
Build and release tasks are maintained locally in `tasks/`; no separate platform
repository is required. Code is licensed under BSD-3-Clause; bundled IBM Plex
fonts retain their OFL-1.1 license.

## Security boundary

- Git fetch is available anonymously over smart HTTP; authenticated fetch and
  push use SSH public-key authentication through `gilti shell`.
- Every configured key has read/write access to every repository and may create
  a repository by pushing to its name for the first time.
- Repository browsing, archives, LFS downloads, and smart HTTP fetches are
  anonymous and read-only; every repository is publicly visible.
- Password authentication, shells, forwarding, and tunnels are disabled; content
  filters are not supported. Optional unauthenticated HTTP writes must be
  enabled explicitly.
- Gilti is a single-replica service backed by one POSIX persistent volume. It is
  not an HA system.

## Container

The image contains a default TOML configuration. SSH-enabled starts also require
an `authorized_keys` file:

```console
docker pull ghcr.io/dimidiumlabs/gilti:nightly
ssh-keygen -q -t ed25519 -N '' -f ./admin
cp ./admin.pub ./authorized_keys
cat >gilti.toml <<'EOF'
[instance]
root_title = "My Git server"

[access]
ssh = true
EOF

docker run --rm \
  --read-only --cap-drop ALL \
  --cap-add CHOWN --cap-add DAC_OVERRIDE --cap-add FOWNER \
  --cap-add SETGID --cap-add SETUID --cap-add SYS_CHROOT \
  --tmpfs /run:rw,nosuid,nodev,noexec,size=32m \
  --tmpfs /tmp:rw,nosuid,nodev,noexec,size=256m \
  -p 8080:8080 -p 2222:2222 \
  -v gilti-state:/var/lib/gilti \
  -v "$PWD/gilti.toml:/etc/gilti/config.toml:ro" \
  -v "$PWD/authorized_keys:/etc/gilti/authorized_keys:ro" \
  ghcr.io/dimidiumlabs/gilti:nightly
```

Gilti requires the configuration path explicitly:

```console
gilti --config /etc/gilti/config.toml
gilti --config /etc/gilti/config.toml --check
gilti --config /etc/gilti/config.toml shell
```

The filename extension selects JSON (`.json`), TOML (`.toml`), or YAML
(`.yaml`/`.yml`). Each file is a Serde representation of the typed `Config`
structure with `server`, `instance`, `git_storage`, `git`, `lfs`, `browser`,
`access`, and `archive` sections.
Unknown fields are rejected and omitted fields receive typed defaults. See the
complete [`deploy/gilti.toml`](deploy/gilti.toml) example.

Durations use values such as `250ms`, `10s`, or `2m`. Byte sizes accept explicit
units such as `32KiB` and `10MiB`. Git storage paths must be absolute and
normalized, and `git_storage.repositories` must be below `git_storage.home`.
When `repositories` is omitted, it defaults to the `repositories` directory
below the configured Git home. The container image and Helm chart mount their
persistent state at `/var/lib/gilti`; custom container storage paths must be
placed on a writable mount with suitable ownership.

`server` owns transport limits and trusted-proxy networks, `git` owns executable
paths and smart-HTTP policy, `lfs` owns object and request limits, and `browser`
owns pagination and presentation limits. `archive.formats` selects the download
formats; supported values are `tar`, `tar.gz`, `tar.bz2`, `tar.xz`, `tar.zst`,
and `zip`. TAR compression is streamed by native Rust codecs rather than
external compressor processes; its buffer and codec levels are configured in
the same `archive` section.

Gilti snapshots the authorized keys file at process startup; changing it takes
effect after a restart. Repositories and the persistent SSH host key live on the
state volume.

## Helm

Configure the allowed public keys in values:

```yaml
ssh:
    authorizedKeys:
        - ssh-ed25519 AAAA... operator@example
```

```console
helm upgrade --install gilti ./deploy/charts/gilti \
  --namespace gilti --create-namespace \
  --values values.yaml \
  --set web.clonePrefix='ssh://git@git.dimidiumlabs.io/'
```

See [`deploy/charts/gilti/README.md`](deploy/charts/gilti/README.md) for persistence, routing,
and public-repository configuration.

## Linux packages

Signed APK, DEB, and RPM packages for AMD64, ARM64, and RISC-V 64 are
published at [`pkg.dimidiumlabs.io/gilti`](https://pkg.dimidiumlabs.io/gilti/). Use the
`nightly` channel for builds from `main` and the `stable` channel for `v*`
releases. GitHub releases also include standalone binaries and a `SHA256SUMS`
manifest. The packages install the service binary, default configuration, and
systemd or OpenRC service definition.

Native packages use the host OpenSSH daemon rather than starting another SSH
server. They create the dedicated `git` account and generate its
`~/.ssh/authorized_keys` with a restricted `gilti shell` forced command. Add one
plain public key per line to `/etc/gilti/authorized_keys`, then restart Gilti:

```console
cat admin.pub | sudo tee -a /etc/gilti/authorized_keys
sudo systemctl restart gilti
ssh git@git.example.test
```

OpenRC users can run `sudo rc-service gilti restart`. The package does not
replace or restart the host `sshd`; it relies on the normal
`.ssh/authorized_keys` lookup for the `git` user. It creates a password-locked
account and refuses to reuse an unmanaged existing `git` account. Do not enable
another authentication source or unrestricted authorized-keys file for this
account. If the host overrides `AuthorizedKeysFile`, include
`/var/lib/gilti/git/.ssh/authorized_keys` in that server configuration. To pass
Git wire-protocol v2 negotiation through OpenSSH, add the following scoped
setting and reload `sshd`; Git remains functional without it:

```text
Match User git
    AcceptEnv GIT_PROTOCOL
```

## Development

Provision tools and run static checks:

```console
mise bootstrap
cargo fmt -- --check
mise run test
mise run clippy
shellcheck scripts/*.sh tests/*.sh
mise run chart -- --chart deploy/charts/gilti --lint-only
```

`mise run clippy` and `mise run test` generate the host license report before
running `bazel build --config=clippy //crates/...` and `bazel test //...`.
Run both with `mise run --jobs=1 clippy ::: test` to generate the report once.
After that, run a single suite with `bazel test //crates/config:load_test`.

On Linux, run `mise run build` after `mise bootstrap` to build the same static
binaries as CI. It generates the license reports and runs `bazel build //:crossbinary`.
The outputs are `bazel-bin/gilti-linux-{amd64,arm64,riscv64}`.

To build just one architecture from the repository root:

```sh
triple=x86_64-unknown-linux-musl
mise run licenses-json -- --manifest-path crates/gilti/Cargo.toml \
    --target "$triple" --output "target/$triple/licenses.json"
bazel build --config=amd64 //crates/gilti
```

For ARM64 use `aarch64-unknown-linux-musl` and `--config=arm64`. For RISC-V
use `riscv64gc-unknown-linux-musl` and `--config=riscv64`. Regenerate the report
for each target when dependencies or bundled licenses change. Bazel embeds
that report and builds the UI assets from source. The binary for the last
build is `bazel-bin/crates/gilti/gilti`.

CI builds native AMD64, ARM64, and RISC-V 64 Linux artifacts once and uses them
for signed Linux packages and the multi-platform image; the Dockerfile does not
compile source code. Pushes to `main` update the `nightly` GitHub Release,
package repositories, image, and chart. A matching `v*` tag publishes the same
artifact version to the stable channels.

## Contributing

We welcome your contributions, including code, bug reports, ideas, and success
stories.

If you are making a contribution for the first time or from a new email, please
add yourself to the `.mailmap`.

### AI policy

You may use AI agents when writing code and documentation. AI is not allowed for
media including images, videos, fonts at all. You must fully read, understand,
and cleanup any code generated by the agent. We ask that you disclose the
agent's use and indicate the tool, model, and extent of contribution.

Contributions should include an Assisted-by tag in the following format:
`Assisted-by: AGENT_NAME:MODEL_VERSION [TOOL1] [TOOL2]`, for example:
`Assisted-by: Claude:claude-4.6-opus coccinelle sparse`

Remember, AI agents should make software better, not worse.

## Licensing

Gilti source code is licensed under [BSD-3-Clause](LICENSE). Documentation is licensed
under CC-BY-4.0. Components installed into the image retain their respective
upstream licenses.
