#!/bin/sh
# SPDX-FileCopyrightText: 2026 Nikolay Govorov
# SPDX-License-Identifier: AGPL-3.0-or-later

set -e

git_home=/var/lib/gilti/git
state=/var/lib/gilti
managed_user_marker=$state/.package-managed-git-user

if ! getent group git >/dev/null; then
  if command -v groupadd >/dev/null; then
    groupadd --system git
  else
    addgroup -S git
  fi
fi

if getent passwd git >/dev/null; then
  [ ! -L "$managed_user_marker" ] &&
    [ -f "$managed_user_marker" ] &&
    [ "$(stat -c %u:%a "$managed_user_marker")" = 0:600 ] || {
      echo "gilti: refusing to reuse an unmanaged existing git account" >&2
      exit 1
    }

  current_home=$(getent passwd git | cut -d: -f6)
  current_shell=$(getent passwd git | cut -d: -f7)
  [ "$current_home" = "$git_home" ] || {
    echo "gilti: managed git user has incompatible home $current_home" >&2
    exit 1
  }
  case $current_shell in
    */nologin|*/false)
      echo "gilti: managed git user must have a valid shell for forced SSH commands" >&2
      exit 1
      ;;
  esac
  id -Gn git | tr ' ' '\n' | grep -qx git || {
    echo "gilti: managed git user must belong to the git group" >&2
    exit 1
  }
else
  if command -v useradd >/dev/null; then
    useradd --system --gid git --home-dir "$git_home" --shell /bin/sh git
  else
    adduser -S -H -G git -h "$git_home" -s /bin/sh git
  fi
  install -d -m 0755 -o root -g root "$state"
  : >"$managed_user_marker"
  chown root:root "$managed_user_marker"
  chmod 0600 "$managed_user_marker"
fi

password=$(getent shadow git | cut -d: -f2)
case $password in
  '!'*|'*'*) ;;
  *)
    echo "gilti: managed git user must have password authentication locked" >&2
    exit 1
    ;;
esac
