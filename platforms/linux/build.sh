#!/bin/sh
set -eu
cd "$(dirname "$0")/../.."
mkdir -p target/linux
rustc --edition=2021 --test platforms/linux/main.rs -o target/linux-tests
target/linux-tests
rustc --edition=2021 -O -C strip=symbols platforms/linux/main.rs -o target/linux/wallpaperio
target/linux/wallpaperio --help
cp platforms/README.md LICENSE target/linux/
tar czf target/Wallpaperio-Linux-x64.tar.gz -C target/linux wallpaperio README.md LICENSE
