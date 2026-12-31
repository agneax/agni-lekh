#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
OUT_DIR="$(cd "$ROOT/.." && pwd)"
APP_ID="os.agneax.agnilekh"
PKG_NAME="agni-lekh"
VERSION="$(sed -n 's/^version = "\([^"]*\)"/\1/p' "$ROOT/Cargo.toml" | head -n1)"
ARCH="amd64"
BUILD_DATE="$(date -u +%Y-%m-%d)"

echo "==> Building Agni Lekh $VERSION ($ARCH) release binaries..."
cd "$ROOT"
OFFLINE_FLAG="--offline"
if [[ "${CI:-}" == "true" || "${ALLOW_ONLINE:-}" == "1" ]]; then
  OFFLINE_FLAG=""
fi
CARGO_INCREMENTAL=0 cargo build --release $OFFLINE_FLAG -p agni-lekh --bin agni-lekh -p agni-lekh-cli --bin agni-lekh-cli

TARGET_RELEASE="$ROOT/target/release"
WORK="$ROOT/target/deb-stage"
rm -rf "$WORK"
mkdir -p "$WORK/DEBIAN"

install -Dm755 "$TARGET_RELEASE/agni-lekh" "$WORK/usr/bin/agni-lekh"
install -Dm755 "$TARGET_RELEASE/agni-lekh-cli" "$WORK/usr/bin/agni-lekh-cli"
strip "$WORK/usr/bin/agni-lekh" "$WORK/usr/bin/agni-lekh-cli" 2>/dev/null || true

install -Dm644 "$ROOT/packaging/linux/$APP_ID.desktop" "$WORK/usr/share/applications/$APP_ID.desktop"
install -Dm644 "$ROOT/packaging/linux/$APP_ID.mime.xml" "$WORK/usr/share/mime/packages/$APP_ID.xml"
mkdir -p "$WORK/usr/share/metainfo"
sed -e "s/@VERSION@/$VERSION/g" -e "s/@DATE@/$BUILD_DATE/g" \
  "$ROOT/packaging/linux/$APP_ID.metainfo.xml.in" >"$WORK/usr/share/metainfo/$APP_ID.metainfo.xml"

mkdir -p "$WORK/usr/share/icons"
cp -R "$ROOT/assets/app-icon/hicolor" "$WORK/usr/share/icons/"

mkdir -p "$WORK/usr/share/doc/$PKG_NAME"
cp "$ROOT/LICENSE-MIT" "$WORK/usr/share/doc/$PKG_NAME/LICENSE-MIT"
cp "$ROOT/LICENSE-APACHE" "$WORK/usr/share/doc/$PKG_NAME/LICENSE-APACHE"
cp "$ROOT/NOTICE" "$WORK/usr/share/doc/$PKG_NAME/NOTICE"

INSTALLED_SIZE="$(du -sk "$WORK/usr" | cut -f1)"

cat >"$WORK/DEBIAN/control" <<EOF
Package: $PKG_NAME
Version: $VERSION
Section: editors
Priority: optional
Architecture: $ARCH
Installed-Size: $INSTALLED_SIZE
Depends: libc6 (>= 2.35), libgcc-s1, libxkbcommon0, libvulkan1 | libegl1
Recommends: libwayland-client0, libx11-6, libx11-xcb1, libxkbcommon-x11-0, libxcursor1, libxi6, libxrandr2, mesa-vulkan-drivers, xdg-desktop-portal, espeak-ng | speech-dispatcher
Maintainer: AgneaxOS <support@agneax.os>
Description: Agni Lekh by AgneaxOS — Native Word Processor
 Agni Lekh is a fast, native word processor for AgneaxOS with a responsive
 ribbon, styles, tables, track changes, references, command palette (Ctrl+K),
 accent colour themes, focus mode, dark mode, and .docx/.odt/.rtf/.md/PDF support.
EOF

cat >"$WORK/DEBIAN/postinst" <<'EOF'
#!/bin/sh
set -e
if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database -q /usr/share/applications || true
fi
if command -v update-mime-database >/dev/null 2>&1; then
  update-mime-database /usr/share/mime || true
fi
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
  gtk-update-icon-cache -q -t -f /usr/share/icons/hicolor || true
elif command -v gtk4-update-icon-cache >/dev/null 2>&1; then
  gtk4-update-icon-cache -q -t -f /usr/share/icons/hicolor || true
fi
EOF
chmod 0755 "$WORK/DEBIAN/postinst"
cp "$WORK/DEBIAN/postinst" "$WORK/DEBIAN/postrm"
chmod 0755 "$WORK/DEBIAN/postrm"

DEB_OUT="$OUT_DIR/${PKG_NAME}_${VERSION}_${ARCH}.deb"
dpkg-deb --build --root-owner-group "$WORK" "$DEB_OUT"
echo "==> Built native .deb package: $DEB_OUT"
ls -lh "$DEB_OUT"
dpkg-deb --info "$DEB_OUT"
