#!/usr/bin/env bash
# Downloads static FFmpeg + FFprobe builds (no system libraries needed) so the
# installers can ship them next to cupcraft.
# Usage: tools/fetch-ffmpeg.sh <linux-x86_64|macos-aarch64|macos-x86_64> <dest-dir>
set -euo pipefail

if [ "$#" -ne 2 ]; then
  echo "usage: $0 <linux-x86_64|macos-aarch64|macos-x86_64> <dest-dir>" >&2
  exit 2
fi
platform="$1"
dest="$2"
mkdir -p "$dest"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

dl() { curl -fL --retry 4 --retry-delay 3 -o "$2" "$1"; }

case "$platform" in
  linux-x86_64)
    dl "https://github.com/BtbN/FFmpeg-Builds/releases/download/latest/ffmpeg-master-latest-linux64-gpl.tar.xz" "$tmp/ff.tar.xz"
    tar -xJf "$tmp/ff.tar.xz" -C "$tmp"
    install -m755 "$tmp"/ffmpeg-*/bin/ffmpeg "$dest/ffmpeg"
    install -m755 "$tmp"/ffmpeg-*/bin/ffprobe "$dest/ffprobe"
    ;;
  macos-aarch64|macos-x86_64)
    arch="${platform#macos-}"; [ "$arch" = "x86_64" ] && arch="amd64" || arch="arm64"
    for tool in ffmpeg ffprobe; do
      dl "https://ffmpeg.martin-riedl.de/redirect/latest/macos/$arch/release/$tool.zip" "$tmp/$tool.zip"
      unzip -oq "$tmp/$tool.zip" -d "$tmp/$tool"
      install -m755 "$tmp/$tool/$tool" "$dest/$tool"
    done
    ;;
  *) echo "unknown platform: $platform" >&2; exit 2 ;;
esac

"$dest/ffmpeg" -version | head -1 || echo "(not runnable on this machine, ok when cross-checking)"
echo "FFmpeg ready in $dest"
