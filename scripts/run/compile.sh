#!/bin/bash
# Builds the React console into react/dist, which heimdall serves at /admin.
set -e

cd "$(dirname "${BASH_SOURCE[0]}")/../../react"

# As in the image: exactly what the lock says, without rewriting it.
if [ ! node_modules/.package-lock.json -nt package-lock.json ]; then
    echo "Installing dependencies..."
    npm ci --legacy-peer-deps
fi

echo "Building React Application for Production..."
if npm run build; then
    echo -e "\033[0;32mBuild successful! The 'dist' folder is ready to be served by Rust.\033[0m"
else
    echo -e "\033[0;31mBuild failed.\033[0m"
    exit 1
fi
