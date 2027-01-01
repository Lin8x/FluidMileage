#!/usr/bin/env bash
# Write made-up files to target/fixtures, to try exports, imports and backups with.
#   scripts/fixtures.sh [small|large|huge]   (10, 1,000 or 100,000 drives; default: large)
source "$(dirname "$0")/lib.sh"
need cargo curl node
cargo build --release -p fluidmileage-devserver
mkdir -p target/fixtures
target/release/fluidmileage-devserver 5901 & trap 'kill %1' EXIT
sleep 1
case "${1:-large}" in small) n=10 ;; large) n=1000 ;; huge) n=100000 ;; *) die "unknown size $1" ;; esac
N=$n node --input-type=module - <<'JS'
import { writeFileSync } from "node:fs";
const call = async (cmd, args) => { const r = await (await fetch("http://127.0.0.1:5901/call", { method: "POST", body: JSON.stringify({ db: "f", cmd, args }) })).json(); if ("err" in r) throw new Error(r.err); return r.ok; };
const today = new Date().toISOString().slice(0, 10), from = `${new Date().getFullYear() - 100}-01-01`;
await call("sample", { today, drives: +process.env.N });
for (const fmt of ["xlsx", "ods", "csv", "tsv", "html", "md", "json", "xml", "txt"]) writeFileSync(`target/fixtures/drives.${fmt}`, Buffer.from(await call("export", { fmt, scope: { a: from, b: today }, title: "Made-up drives" }), "base64"));
for (const fmt of ["xlsx", "csv", "kml", "gpx", "geojson"]) writeFileSync(`target/fixtures/places.${fmt}`, Buffer.from(await call("export", { fmt, scope: { places: true }, title: "Made-up places" }), "base64"));
JS
ls -l target/fixtures
