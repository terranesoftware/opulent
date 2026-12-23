set -eu

VERSION=$(curl "https://raw.githubusercontent.com/terranesoftware/opulent/main/versions.toml" -fsSL | awk -F '"' '/^atelier = / {print $2}')

mkdir "$HOME/.opulent/binaries" "$HOME/.opulent/toolchains" -p
curl "https://github.com/terranesoftware/opulent/releases/download/atelier-$VERSION/x86_64-linux" -fsSL -o "$HOME/.opulent/binaries/atelier"
chmod +x "$HOME/.opulent/binaries/atelier"

cat > "$HOME/.opulent/env" << EOF
case ":$PATH:" in
    *":$HOME/.opulent/binaries:"*) ;;
    *) export PATH="$HOME/.opulent/binaries:$PATH" ;;
esac
EOF

for file in "$HOME/.bashrc" "$HOME/.profile" "$HOME/.zshrc"; do
    if [ -f "$file" ] && ! grep '. "$HOME/.opulent/env"' "$file" -qF; then
        echo '. "$HOME/.opulent/env"' >> "$file"
    fi
done