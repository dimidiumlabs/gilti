#!/bin/sh
# SPDX-FileCopyrightText: 2026 Nikolay Govorov
# SPDX-License-Identifier: AGPL-3.0-or-later

set -e

/usr/libexec/gilti/prepare-authorized-keys

if [ -x /bin/systemctl ] && [ -d /run/systemd/system ] && [ -f /usr/lib/systemd/system/gilti.service ]; then
  /bin/systemctl daemon-reload
  /bin/systemctl enable gilti
fi

if command -v rc-update >/dev/null && [ -f /etc/init.d/gilti ]; then
  rc-update add gilti default
fi
