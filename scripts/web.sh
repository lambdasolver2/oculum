#!/usr/bin/env bash
# OCULUM web workflow wrapper (mirrors anomalyco/opencode-rune: Rust -> wasm32 -> wasm-bindgen -> static folder).
#   scripts/web.sh dev            fast unoptimized wasm build into apps/web/dist
#   scripts/web.sh build          release size build into apps/web/dist
#   scripts/web.sh speed          production speed build (requires wasm-opt)
#   scripts/web.sh serve [port]   serve apps/web/dist with the Rust oculum-serve binary (default 5199)
#   scripts/web.sh dev --watch    build + serve with Rune's reload-on-change watcher
# Extra flags after dev/build are passed straight to Rune's scripts/web-build.sh.
set -euo pipefail
root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
out=${OCULUM_OUT:-apps/web/dist}
copy_page() {
  cp apps/web/index.html "$out/index.html"
  cp apps/web/render.js "$out/render.js"
  cp apps/web/vision.js "$out/vision.js"
  mkdir -p "$out/anatomy"
  cp apps/web/anatomy/*.mesh apps/web/anatomy/ATTRIBUTION.md "$out/anatomy/"
  cp -r apps/web/anatomy/detail "$out/anatomy/"
  cp -r apps/web/anatomy/extras "$out/anatomy/"
  mkdir -p "$out/anatomy/"{archive,radiograph,volumes,scans,voxels}
  cp apps/web/anatomy/mr-*.bin "$out/anatomy/"
  cp apps/web/anatomy/voxels/{*.vox,README.md} "$out/anatomy/voxels/"
  cp apps/web/anatomy/archive/{*.idx,README.md} "$out/anatomy/archive/"
  cp apps/web/anatomy/radiograph/{*.gray,README.md} "$out/anatomy/radiograph/"
  cp apps/web/anatomy/volumes/{*.ctz,*.bin,README.md,SHA256SUMS} "$out/anatomy/volumes/"
  cp apps/web/anatomy/scans/{*.bin,README.md} "$out/anatomy/scans/"
  cp -r apps/web/anatomy/{sections,exams} "$out/anatomy/"
  rm -f "$out/app.d.ts" "$out/app_bg.wasm.d.ts"
  # Build id polled by the page shell: an open browser reloads itself when a new build appears.
  local gid sha
  gid=web
  sha=$(sha1sum "$out/app_bg.wasm" | cut -c1-12)
  local page
  page=$(cat "$out/index.html" "$out/render.js" "$out/vision.js" apps/web/sw.js "$out/anatomy/"*.mesh "$out/anatomy/detail/"*.mesh "$out/anatomy/extras/"*.mesh "$out/anatomy/archive/"*.idx "$out/anatomy/volumes/"*.ctz "$out/anatomy/radiograph/"*.gray "$out/anatomy/"*.bin "$out/anatomy/volumes/"*.bin "$out/anatomy/scans/"*.bin "$out/anatomy/voxels/"*.vox "$out/anatomy/sections/"*.rgb "$out/anatomy/exams/"*.bin | sha1sum | cut -c1-8)
  sed "s/__BUILD_ID__/$sha-$page/g" apps/web/sw.js > "$out/sw.js"
  # Include all generated Rune bridge chunks. Asset URLs are relative to the
  # service-worker scope so the same bundle works at a Pages subpath.
  (cd "$out" && find anatomy snippets -type f ! -name fibres.bin \( -name '*.mesh' -o -name '*.js' -o -name '*.idx' -o -name '*.gray' -o -name '*.ctz' -o -name '*.bin' -o -name '*.vox' -o -name '*.rgb' \) -print | sort) > "$out/offline.txt"
  printf '%s\n' ./ index.html app.js render.js vision.js app_bg.wasm Inter-Medium.ttf Inter-Regular.ttf Inter-SemiBold.ttf >> "$out/offline.txt"
  if [[ -s "$out/spell.wasm" ]]; then echo spell.wasm >> "$out/offline.txt"; fi
  # Content hashes only: an identical rebuild never prompts a reload.
  printf '{"build":"%s-%s-%s"}\n' "$gid" "$sha" "$page" > "$out/version.json"
}
case "${1:-dev}" in
  dev)
    shift || true
    scripts/web-build.sh oculum-web --dev --out "$out" "$@"
    copy_page
    ;;
  build)
    shift || true
    scripts/web-build.sh oculum-web --size --out "$out" "$@"
    copy_page
    ;;
  speed)
    shift
    # Keep fat LTO, a single codegen unit and abort-on-panic from the
    # release preset, but override both size-oriented optimization passes.
    export CARGO_PROFILE_RELEASE_OPT_LEVEL=3
    export RUSTFLAGS="${RUSTFLAGS:-} -C target-feature=+simd128 -C link-arg=-zstack-size=2097152"
    scripts/web-build.sh oculum-web --size --opt-level 3 --out "$out" "$@"
    copy_page
    ;;
  serve)
    shift || true
    port="${1:-5199}"
    if [[ ! -x target/release/oculum-serve && ! -x target/debug/oculum-serve ]]; then
      echo "building oculum-serve..." >&2
      cargo build --release -p oculum-serve >&2
    fi
    if [[ -x target/release/oculum-serve ]]; then
      exec target/release/oculum-serve "$port" "$out"
    else
      exec target/debug/oculum-serve "$port" "$out"
    fi
    ;;
  *)
    echo "usage: scripts/web.sh [dev|build|speed|serve] [extra flags]" >&2
    exit 2
    ;;
esac
