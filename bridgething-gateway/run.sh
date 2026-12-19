#!/usr/bin/env bash
# Startet den ha-agent und verbindet bei Abbruch (Kabel gezogen, Neustart des Car Thing) neu.
set -u
OPTS=/data/options.json
opt() { jq -r "$1 // empty" "$OPTS"; }

export DEVICE_URL="$(opt .device_url)"
export HA_URL="$(opt .ha_url)"
export HA_TOKEN="$(opt .ha_token)"
export ENTITIES="$(jq -r '(.entities // []) | join(",")' "$OPTS")"
export ACTIVATE="$(opt .activate_home_assistant_app)"
export RUST_LOG="${RUST_LOG:-info}"

# Home-Assistant-App aus dem offiziellen Katalog (Version/Prüfsumme aus catalog.json)
APP_ID="019e7f1a-bcea-7187-a438-4e182be86a33"
BUNDLE=/data/home-assistant-app.zip
if [ ! -s "$BUNDLE" ]; then
  echo "Lade die Home-Assistant-App für das Car Thing ..."
  URL="https://apps.bridgething.com/r/$APP_ID/0.1.1.zip"
  SUM="fd95103640df5b31c198d4b19df40450efb1b4408ef51f4e44dfae1318feeae0"
  if curl -fsSL -o "$BUNDLE" "$URL" && echo "$SUM  $BUNDLE" | sha256sum -c - >/dev/null 2>&1; then
    echo "App heruntergeladen und Prüfsumme ok."
  else
    echo "WARNUNG: App-Download/Prüfsumme fehlgeschlagen, installiere ohne App-Update." >&2
    rm -f "$BUNDLE"
  fi
fi
export APP_BUNDLE="$BUNDLE"
export APP_ID

while true; do
  ha-agent || true
  echo "Verbindung zum Car Thing beendet, neuer Versuch in 5 s ..."
  sleep 5
done
