#!/bin/bash

cargo build --release

sha256sum ./target/release/weatherbird
