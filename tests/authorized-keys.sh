#!/bin/sh
# SPDX-FileCopyrightText: 2026 Nikolay Govorov
# SPDX-License-Identifier: AGPL-3.0-or-later

set -eu

root=$(CDPATH='' cd -- "$(dirname -- "$0")/.." && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT HUP INT TERM

ssh-keygen -q -t ed25519 -N '' -f "$work/key"
{
  printf '%s\n' '# trusted deployment keys'
  cat "$work/key.pub"
} >"$work/source"

GILTI_AUTHORIZED_KEYS_SOURCE=$work/source \
GILTI_AUTHORIZED_KEYS_DESTINATION=$work/home/.ssh/authorized_keys \
GILTI_GIT_USER=$(id -un) \
GILTI_GIT_GROUP=$(id -gn) \
  "$root/deploy/scripts/prepare-authorized-keys.sh"

generated=$work/home/.ssh/authorized_keys
[ "$(stat -c %a "$generated")" = 600 ]
[ "$(wc -l <"$generated")" -eq 1 ]
grep -Fq \
  'command="/usr/local/bin/gilti --config /etc/gilti/config.toml shell",no-port-forwarding,no-X11-forwarding,no-agent-forwarding,no-pty,no-user-rc,restrict ssh-ed25519 ' \
  "$generated"

checksum=$(sha256sum "$generated")
printf '%s\n' 'command="/bin/sh" ssh-ed25519 invalid' >"$work/source"
if GILTI_AUTHORIZED_KEYS_SOURCE=$work/source \
  GILTI_AUTHORIZED_KEYS_DESTINATION=$generated \
  GILTI_GIT_USER=$(id -un) \
  GILTI_GIT_GROUP=$(id -gn) \
    "$root/deploy/scripts/prepare-authorized-keys.sh" >/dev/null 2>&1; then
  echo 'accepted an authorized key containing caller-controlled options' >&2
  exit 1
fi
[ "$(sha256sum "$generated")" = "$checksum" ]
