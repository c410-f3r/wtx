#!/usr/bin/env bash

set -euxo pipefail

if [ -z "${SMTP_SINK:-}" ]; then
  if command -v smtp-sink >/dev/null 2>&1; then
    SMTP_SINK="$(command -v smtp-sink)"
  elif [ -x /usr/sbin/smtp-sink ]; then
    SMTP_SINK="/usr/sbin/smtp-sink"
  elif [ -x /usr/lib/postfix/sbin/smtp-sink ]; then
    SMTP_SINK="/usr/lib/postfix/sbin/smtp-sink"
  else
    echo "smtp-sink was not found"
    exit 1
  fi
fi

export SMTP_SINK
cargo run -p wtx-internal --features smtp-sink --bin smtp_sink
