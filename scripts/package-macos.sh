#!/bin/sh
set -eu

if [ "$#" -lt 2 ] || [ "$#" -gt 3 ]; then
    echo "Usage: $0 <Rust target> <architecture> [version]" >&2
    exit 2
fi

target="$1"
architecture="$2"
version="${3:-0.0.0}"
version="${version#v}"
# macOS only accepts numeric versions, so v1.2.3-beta.1 becomes 1.2.3
version="${version%%-*}"
app_name="singit"
binary_name="iced-app"
bundle="dist/${app_name}.app"
contents="${bundle}/Contents"
macos_dir="${contents}/MacOS"
resources_dir="${contents}/Resources"
dmg_root="dist/dmg-root-${architecture}"
dmg_path="dist/${app_name}-${architecture}.dmg"
release_binary="target/${target}/release/${binary_name}"
iconset="dist/singit.iconset"
icon_file="${resources_dir}/singit.icns"

if ! printf '%s\n' "$version" | grep -Eq '^[0-9]+\.[0-9]+\.[0-9]+$'; then
    echo "Version must look like v1.2.3 or 1.2.3, got: ${version}" >&2
    exit 2
fi

if [ ! -x "$release_binary" ]; then
    echo "Release binary not found: ${release_binary}" >&2
    exit 1
fi

mkdir -p "$macos_dir" "$resources_dir" "$dmg_root"
cp "$release_binary" "${macos_dir}/${binary_name}-bin"

mkdir -p "$iconset"
sips -z 16 16 logo.png --out "${iconset}/icon_16x16.png"
sips -z 32 32 logo.png --out "${iconset}/icon_16x16@2x.png"
sips -z 32 32 logo.png --out "${iconset}/icon_32x32.png"
sips -z 64 64 logo.png --out "${iconset}/icon_32x32@2x.png"
sips -z 128 128 logo.png --out "${iconset}/icon_128x128.png"
sips -z 256 256 logo.png --out "${iconset}/icon_128x128@2x.png"
sips -z 256 256 logo.png --out "${iconset}/icon_256x256.png"
sips -z 512 512 logo.png --out "${iconset}/icon_256x256@2x.png"
sips -z 512 512 logo.png --out "${iconset}/icon_512x512.png"
sips -z 1024 1024 logo.png --out "${iconset}/icon_512x512@2x.png"
iconutil -c icns "$iconset" -o "$icon_file"

printf '%s\n' \
    '#!/bin/sh' \
    'cd "$(dirname "$0")/../Resources"' \
    'exec ../MacOS/iced-app-bin "$@"' \
    > "${macos_dir}/${app_name}"
chmod +x "${macos_dir}/${app_name}" "${macos_dir}/${binary_name}-bin"

cat > "${contents}/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleDevelopmentRegion</key>
    <string>en</string>
    <key>CFBundleDisplayName</key>
    <string>singit</string>
    <key>CFBundleExecutable</key>
    <string>singit</string>
    <key>CFBundleIconFile</key>
    <string>singit</string>
    <key>CFBundleIdentifier</key>
    <string>app.singit.desktop</string>
    <key>CFBundleInfoDictionaryVersion</key>
    <string>6.0</string>
    <key>CFBundleName</key>
    <string>singit</string>
    <key>CFBundlePackageType</key>
    <string>APPL</string>
    <key>CFBundleShortVersionString</key>
    <string>0.0.0</string>
    <key>CFBundleVersion</key>
    <string>0.0.0</string>
    <key>LSMinimumSystemVersion</key>
    <string>12.0</string>
    <key>NSHighResolutionCapable</key>
    <true/>
</dict>
</plist>
PLIST

plutil -replace CFBundleShortVersionString -string "$version" "${contents}/Info.plist"
plutil -replace CFBundleVersion -string "$version" "${contents}/Info.plist"
plutil -lint "${contents}/Info.plist"
lipo -archs "${macos_dir}/${binary_name}-bin"

cp -R "$bundle" "$dmg_root/"
ln -s /Applications "${dmg_root}/Applications"
cp "$icon_file" "${dmg_root}/.VolumeIcon.icns"
if command -v SetFile >/dev/null 2>&1; then
    SetFile -a C "$dmg_root"
fi

hdiutil create \
    -volname "$app_name" \
    -srcfolder "$dmg_root" \
    -ov \
    -format UDZO \
    "$dmg_path"

echo "Created ${dmg_path}"
