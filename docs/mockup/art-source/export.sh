#!/bin/sh
# Renders the art and exports it into the app: static/img/*.webp and templates/_hall*.html, _sparks.html.
# Needs Node and Microsoft Edge (path in lib.mjs). Works in a temp folder, so the repo gets only the results.
set -e
here=$(cd "$(dirname "$0")" && pwd); work=$(mktemp -d); cp "$here"/* "$work"; cd "$work"; mkdir img
npm init -y >/dev/null
npm i --silent puppeteer-core
node render-hall.mjs 1.25; node render-props.mjs; node render-hat-and-seal.mjs; node render-crests.mjs
node export.mjs "$here/../../.."
rm -rf "$work"
