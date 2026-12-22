#!/bin/sh
set -eu
cd "$(dirname "$0")"
for model in operator weapons gear park props; do
    "${SCULTA:-sculta}" eval --strict --scene --out "$model.obj" "$model.pipe"
done
