#!/bin/bash
# Runs cargo tests for every crate under /root/rust, refreshing copies from
# the project first. Run inside WSL Debian:
#   bash /mnt/c/Users/liden/projects/tetssts/elyprismlauncher/scripts/run_port_tests.sh
export PATH="/root/.cargo/bin:/usr/local/bin:/usr/bin:/bin"
SRC="/mnt/c/Users/liden/projects/tetssts/elyprismlauncher/rust"
: > /root/t10.log
for dir in "$SRC"/*/; do
  crate=$(basename "$dir")
  case "$crate" in target|time|shaderpackmodel) continue;; esac
  rm -rf "/root/$crate"
  cp -r "$dir" "/root/$crate"
  echo "== $crate ==" >> /root/t10.log
  cd "/root/$crate" || continue
  cargo test >> /root/t10.log 2>&1
done
echo 0 > /root/t10.exit
