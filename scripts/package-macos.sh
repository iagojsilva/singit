#!/bin/sh
set -eu

if [ "$#" -ne 2 ]; then
    echo "Usage: $0 <Rust target> <architecture>" >&2
    exit 2
fi

target="$1"
architecture="$2"
app_name="SingIt"
binary_name="iced-app"
bundle="dist/${app_name}.app"
contents="${bundle}/Contents"
macos_dir="${contents}/MacOS"
resources_dir="${contents}/Resources"
dmg_root="dist/dmg-root-${architecture}"
dmg_path="dist/${app_name}-${architecture}.dmg"
release_binary="target/${target}/release/${binary_name}"

if [ ! -x "$release_binary" ]; then
    echo "Release binary not found: ${release_binary}" >&2
    exit 1
fi

mkdir -p "$macos_dir" "$resources_dir" "$dmg_root"
cp "$release_binary" "${macos_dir}/${binary_name}-bin"
cp -R public "${resources_dir}/public"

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
    <string>SingIt</string>
    <key>CFBundleExecutable</key>
    <string>SingIt</string>
    <key>CFBundleIdentifier</key>
    <string>app.singit.desktop</string>
    <key>CFBundleInfoDictionaryVersion</key>
    <string>6.0</string>
    <key>CFBundleName</key>
    <string>SingIt</string>
    <key>CFBundlePackageType</key>
    <string>APPL</string>
    <key>CFBundleShortVersionString</key>
    <string>0.1.0</string>
    <key>CFBundleVersion</key>
    <string>1</string>
    <key>LSMinimumSystemVersion</key>
    <string>12.0</string>
    <key>NSHighResolutionCapable</key>
    <true/>
</dict>
</plist>
PLIST

plutil -lint "${contents}/Info.plist"
lipo -archs "${macos_dir}/${binary_name}-bin"

cp -R "$bundle" "$dmg_root/"
ln -s /Applications "${dmg_root}/Applications"

hdiutil create \
    -volname "$app_name" \
    -srcfolder "$dmg_root" \
    -ov \
    -format UDZO \
    "$dmg_path"

echo "Created ${dmg_path}"
