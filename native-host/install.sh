install -Dm755 target/release/context-speak-host \
  "$HOME/.local/bin/context-speak-host"

mkdir -p "$HOME/.var/app/org.ecosia.Browser/config/context-speak"

cat > "$HOME/.var/app/org.ecosia.Browser/config/context-speak/launch-host" <<EOF
#!/bin/sh
exec /usr/bin/flatpak-spawn --host "$HOME/.local/bin/context-speak-host"
EOF

chmod +x "$HOME/.var/app/org.ecosia.Browser/config/context-speak/launch-host"
