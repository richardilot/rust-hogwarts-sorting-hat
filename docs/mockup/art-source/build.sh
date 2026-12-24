#!/bin/sh
# Rebuilds ../hall-mockup.html. Needs Node and Microsoft Edge (path in lib.mjs). Works in a temp folder, so the repo stays clean.
set -e
here=$(cd "$(dirname "$0")" && pwd); work=$(mktemp -d); cp "$here"/* "$work"; cd "$work"; mkdir img
npm init -y >/dev/null
npm i --silent puppeteer-core @fontsource/cinzel @fontsource/cormorant-garamond @fontsource/cormorant-sc
node render-hall.mjs 1.25; node render-props.mjs; node render-hat-and-seal.mjs; node render-crests.mjs
node build.mjs "$here/../../.." "$here/../hall-mockup.html"
rm -rf "$work"
