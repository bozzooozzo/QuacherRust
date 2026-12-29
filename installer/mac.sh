#!/bin/sh
# Crea dist/Quacher-mac.zip con Quacher.app per Mac Intel e Apple Silicon. Va eseguito su un Mac, dalla cartella del progetto.
set -e
VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
export MACOSX_DEPLOYMENT_TARGET=11.0
for target in aarch64-apple-darwin x86_64-apple-darwin; do
  rustup target add $target
  cargo build --release --bin quacher --target $target
done
APP=dist/Quacher.app
mkdir -p "$APP/Contents/MacOS"
lipo -create -output "$APP/Contents/MacOS/quacher" target/aarch64-apple-darwin/release/quacher target/x86_64-apple-darwin/release/quacher
cat > "$APP/Contents/Info.plist" <<P
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>CFBundleName</key><string>Quacher</string>
  <key>CFBundleIdentifier</key><string>com.audie.quacher</string>
  <key>CFBundleExecutable</key><string>quacher</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>$VERSION</string>
  <key>CFBundleVersion</key><string>$VERSION</string>
  <key>LSMinimumSystemVersion</key><string>11.0</string>
  <key>LSApplicationCategoryType</key><string>public.app-category.action-games</string>
  <key>NSHighResolutionCapable</key><true/>
  <key>NSLocalNetworkUsageDescription</key><string>Serve per giocare con gli amici sulla stessa rete.</string>
</dict></plist>
P
# Firma locale: senza, i Mac con chip Apple non lo aprono nemmeno.
codesign --force --sign - "$APP"
ditto -c -k --keepParent "$APP" dist/Quacher-mac.zip
echo "Pronto: dist/Quacher-mac.zip"
