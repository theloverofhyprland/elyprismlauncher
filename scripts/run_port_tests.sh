#!/bin/bash
# Runs cargo tests for all ported crates under /root/rust, logging results.
export PATH="/root/.cargo/bin:/usr/local/bin:/usr/bin:/bin"
cd /root || exit 1
: > /root/t10.log
for crate in version commandline exponentialseries instancecopyprefs stringutils javainstall asserthelpers filters postlaunchcommand parseutils; do
  rm -rf "/root/$crate"
  cp -r "/mnt/c/Users/liden/projects/tetssts/elyprismlauncher/rust/$crate" "/root/$crate"
  echo "== $crate ==" >> /root/t10.log
  cd "/root/$crate" || continue
  cargo test >> /root/t10.log 2>&1
done
echo 0 > /root/t10.exit
