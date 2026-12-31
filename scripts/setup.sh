#!/bin/bash

# Install jq
apt update && apt install jq -y

# Create $RELEASE variable
#RELEASE=$(curl -X 'GET' 'https://forgejo.starlordv125.net/api/v1/repos/starlordv125/weatherbird/releases/latest' -H 'accept: application/json' | (TEMPVAR=$(jq -r '.id');echo $(($TEMPVAR + 1))))

# Release setup
mkdir package
mkdir package/weatherbird-linux-amd64

# Man setup
gzip man/weatherbird.1

# Debian setup
mkdir -p package/deb/weatherbird/DEBIAN/
mkdir -p package/deb/weatherbird/usr/share/bash-completion/completions/
touch package/deb/weatherbird/DEBIAN/control
mkdir -p package/deb/weatherbird/usr/bin
mkdir -p package/deb/weatherbird/usr/share/man/man1/

# RPM setup
cargo install cargo-generate-rpm
