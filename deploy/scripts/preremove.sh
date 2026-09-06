#!/bin/sh
# SPDX-FileCopyrightText: 2026 Nikolay Govorov
# SPDX-License-Identifier: AGPL-3.0-or-later

set -e

if [ -x /bin/systemctl ] && [ -d /run/systemd/system ] && [ -f /usr/lib/systemd/system/gilti.service ]; then
  /bin/systemctl stop gilti.service || true
  /bin/systemctl disable gilti.service || true
fi

if command -v rc-service >/dev/null && [ -f /etc/init.d/gilti ]; then
  rc-service gilti stop || true
  rc-update del gilti || true
fi
