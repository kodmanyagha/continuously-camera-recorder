#!/bin/bash
set -e
cd "$(dirname "$0")/.."

name=continuously-camera-recorder
app="$HOME/.local/bin/$name"
icons="$HOME/.local/share/icons/hicolor"
apps="$HOME/.local/share/applications"
services="$HOME/.config/systemd/user"

cargo build --release

install -Dm755 "target/release/$name" "$app"
install -Dm644 install/icon.svg "$icons/scalable/apps/$name.svg"
install -Dm644 "install/$name.service" "$services/$name.service"
mkdir -p "$apps"
sed "s|HOME_FOLDER|$HOME|" "install/$name.desktop" > "$apps/$name.desktop"

gtk-update-icon-cache -q -t -f "$icons" || true
update-desktop-database "$apps" || true

systemctl --user daemon-reload
systemctl --user enable "$name"
pkill -f "^$app" || true
systemctl --user restart "$name"
echo "Kuruldu. Kayıt arka planda başladı, pencere için uygulama menüsünden aç."
