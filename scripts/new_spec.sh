#!/usr/bin/env bash
set -euo pipefail

if [ $# -ne 1 ]; then
  echo "Usage: $0 <feature-name>"
  exit 1
fi

name="$1"
date_prefix="$(date +%Y%m%d)"
out="specs/${date_prefix}-${name}.md"

if [ -f "$out" ]; then
  echo "Spec already exists: $out"
  exit 1
fi

cp specs/TEMPLATE.md "$out"
sed -i "1s#<feature-name>#${name}#" "$out"
echo "Created: $out"
