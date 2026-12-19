#!/usr/bin/env bash
# Deploys the FoodScope Rust server to the vm8g VM: runs the CI gate (scripts/ci.sh), builds a static musl
# binary, ships it with the Docker files in deploy/, rebuilds the image, swaps the container and checks /healthz
# plus a rendered page (/en/).
# Usage: bash server/scripts/deploy.sh          (DEPLOY_HOST defaults to vm8g)
# The image that was running is kept as foodscope:prev. If the new container is not healthy, it is rolled back.
# Builds from the working tree: server/ is not a separate repository, so there is no commit to pin.
set -euo pipefail

HOST=${DEPLOY_HOST:-vm8g}
STACK=/opt/stacks/foodscope
IMAGE=foodscope:latest
PORT_REMOTE=8810 # must match PORT in deploy/compose.yaml
TARGET=x86_64-unknown-linux-musl
SSH_OPTS=(-o ConnectTimeout=15 -o BatchMode=yes)

root=$(cd "$(dirname "$0")/.." && pwd)
# Git Bash's ssh cannot run the Windows ProxyCommand (cloudflared) that reaches vm8g; use Windows OpenSSH when present.
if [ -x /c/Windows/System32/OpenSSH/ssh.exe ]; then PATH="/c/Windows/System32/OpenSSH:$PATH"; fi
cd "$root"

echo "== test (scripts/ci.sh)"
bash scripts/ci.sh

echo "== build $TARGET"
# rust-lld with the self-contained musl libc: Windows hosts have no musl cc linker.
RUSTFLAGS="-C linker=rust-lld -C link-self-contained=yes" cargo build --release --locked --target "$TARGET" --quiet
bin="$root/target/$TARGET/release/foodscope"
[ -s "$bin" ] || { echo "build produced no binary"; exit 1; }
want=$(sha256sum "$bin" | cut -d' ' -f1)
echo "binary $(wc -c < "$bin") bytes, sha256 ${want:0:16}"

echo "== ship to $HOST"
scp -q "${SSH_OPTS[@]}" "$bin" "$HOST:/tmp/foodscope.new"
# vm8g logs in as a non-root user with passwordless sudo
tar cf - -C "$root/deploy" Dockerfile compose.yaml | ssh "${SSH_OPTS[@]}" "$HOST" "S=; [ \$(id -u) = 0 ] || S='sudo -n'; \$S mkdir -p $STACK && \$S tar xf - -C $STACK --no-same-owner"

echo "== swap container on $HOST"
ssh "${SSH_OPTS[@]}" "$HOST" "bash -s" <<REMOTE
set -u
S=; [ \$(id -u) = 0 ] || S='sudo -n'
cd $STACK
got=\$(sha256sum /tmp/foodscope.new | cut -d' ' -f1)
if [ "\$got" != "$want" ]; then echo "binary checksum mismatch, not deploying"; rm -f /tmp/foodscope.new; exit 1; fi
\$S install -m 755 /tmp/foodscope.new foodscope
rm -f /tmp/foodscope.new
# keep the running image as foodscope:prev for rollback
\$S docker image inspect $IMAGE >/dev/null 2>&1 && \$S docker tag $IMAGE foodscope:prev
\$S docker compose build --quiet || { echo "image build failed"; exit 1; }

# Healthy only when the running container uses the named image, /healthz answers (a stale container also answers)
# and a page renders: the site URL is read on first render, so a bad SITE_URL passes /healthz and fails only there.
serving() {
  local want_id running
  want_id=\$(\$S docker image inspect --format '{{.Id}}' "\$1" 2>/dev/null) || return 1
  running=\$(\$S docker inspect --format '{{.Image}}' "\$(\$S docker compose ps -q foodscope)" 2>/dev/null) || return 1
  [ -n "\$running" ] && [ "\$running" = "\$want_id" ] \
    && curl -fs -o /dev/null --max-time 3 http://127.0.0.1:$PORT_REMOTE/healthz \
    && curl -fs -o /dev/null --max-time 5 http://127.0.0.1:$PORT_REMOTE/en/
}
wait_for() {
  for _ in \$(seq 1 20); do sleep 1; serving "\$1" && return 0; done
  return 1
}

if \$S docker compose up -d --remove-orphans && wait_for $IMAGE; then
  echo "healthy"
  exit 0
fi
echo "unhealthy, rolling back"
\$S docker compose logs --tail 40 foodscope || true
\$S docker compose down || true
if \$S docker image inspect foodscope:prev >/dev/null 2>&1; then
  \$S docker tag foodscope:prev $IMAGE
  if \$S docker compose up -d --no-build && wait_for $IMAGE; then echo "rolled back to foodscope:prev"; else echo "previous image is unhealthy too"; fi
else
  echo "no previous image to roll back to"
fi
exit 1
REMOTE
echo "== deployed"
