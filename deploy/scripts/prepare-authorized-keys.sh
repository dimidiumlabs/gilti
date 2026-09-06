#!/bin/sh
# SPDX-FileCopyrightText: 2026 Nikolay Govorov
# SPDX-License-Identifier: AGPL-3.0-or-later

set -eu
umask 077

source=${GILTI_AUTHORIZED_KEYS_SOURCE:-/etc/gilti/authorized_keys}
destination=${GILTI_AUTHORIZED_KEYS_DESTINATION:-/var/lib/gilti/git/.ssh/authorized_keys}
git_user=${GILTI_GIT_USER:-git}
git_group=${GILTI_GIT_GROUP:-git}
directory=$(dirname "$destination")
home=$(dirname "$directory")
temporary=$directory/.authorized_keys.tmp.$$
candidate=$directory/.authorized_keys.key.$$

cleanup() {
  rm -f "$temporary" "$candidate"
}
trap cleanup EXIT HUP INT TERM

[ -r "$source" ] && [ ! -L "$source" ] || {
  echo "gilti: authorized keys source is not a readable regular path: $source" >&2
  exit 1
}
command -v ssh-keygen >/dev/null 2>&1 || {
  echo "gilti: ssh-keygen is required to validate authorized keys" >&2
  exit 1
}

if [ "$(id -u)" -eq 0 ]; then
  [ ! -L "$home" ] && [ -d "$home" ] || {
    echo "gilti: refusing unsafe git home: $home" >&2
    exit 1
  }
  [ "$(stat -c %U:%G:%a "$home")" = "root:$git_group:750" ] || {
    echo "gilti: unexpected ownership or mode for git home: $home" >&2
    exit 1
  }
  [ ! -L "$directory" ] || {
    echo "gilti: refusing symlinked SSH directory: $directory" >&2
    exit 1
  }
  install -d -m 0750 -o root -g "$git_group" "$directory"
  [ ! -L "$destination" ] || {
    echo "gilti: refusing symlinked authorized_keys: $destination" >&2
    exit 1
  }
else
  [ "$(id -un)" = "$git_user" ] || {
    echo "gilti: must run as root or $git_user" >&2
    exit 1
  }
  install -d -m 0700 "$directory"
fi
: >"$temporary"

while IFS= read -r key || [ -n "$key" ]; do
  case $key in
    ''|'#'*) continue ;;
    ssh-*' '*|ecdsa-*' '*|sk-*' '*) ;;
    *)
      echo "gilti: invalid SSH public key in $source" >&2
      exit 1
      ;;
  esac

  printf '%s\n' "$key" >"$candidate"
  ssh-keygen -l -f "$candidate" >/dev/null 2>&1 || {
    echo "gilti: invalid SSH public key in $source" >&2
    exit 1
  }
  printf '%s %s\n' \
    'command="/usr/local/bin/gilti --config /etc/gilti/config.toml shell",no-port-forwarding,no-X11-forwarding,no-agent-forwarding,no-pty,no-user-rc,restrict' \
    "$key" >>"$temporary"
done <"$source"

if [ "$(id -u)" -eq 0 ]; then
  chown root:"$git_group" "$temporary"
  chmod 0640 "$temporary"
else
  chmod 0600 "$temporary"
fi
mv -f "$temporary" "$destination"
