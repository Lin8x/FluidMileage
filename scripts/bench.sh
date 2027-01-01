#!/usr/bin/env bash
# Speed check with 100,000 drives and 20,000 places. Fails when something is over its limit.
source "$(dirname "$0")/lib.sh"
need cargo
cargo test --profile quick -p fluidmileage-core --test app -- --ignored --nocapture
