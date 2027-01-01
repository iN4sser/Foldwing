#!/bin/sh
# What Linux needs to build Foldwing. Extra package names can follow.
set -e
sudo apt-get update
sudo apt-get install -y --no-install-recommends \
  build-essential pkg-config patchelf file libwebkit2gtk-4.1-dev libgtk-3-dev \
  librsvg2-dev libayatana-appindicator3-dev libxdo-dev "$@"
