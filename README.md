# bridgething Gateway – Home-Assistant-Add-on

Lässt ein Spotify **Car Thing** (mit [bridgething](https://bridgething.com) geflasht) direkt am
Home-Assistant-Host (z. B. NUC) per USB laufen – ohne Handy.

## Funktionsweise
Das Car Thing stellt per USB ein CDC-NCM-Netzwerk (DHCP-Server, `10.42.1.x`) bereit und bietet auf Port 8892
den Gateway-WebSocket an. Das Add-on (`ha-agent`, basiert auf dem `bridgething-host-gateway`-Code) verbindet sich
dort als Gateway, tunnelt die HA-WebSocket-Verbindung der Car-Thing-App, installiert die offizielle
„Home Assistant“-App und trägt URL/Token/Entitäten ein.

## Installation
1. In HA: Einstellungen → Add-ons → Add-on-Store → ⋮ → Repositories → `https://github.com/TheSema/bridgething-ha-addon` eintragen.
2. Seite neu laden, dann erscheint „bridgething Gateway“ im Store.
3. „bridgething Gateway“ installieren (der erste Build kompiliert Rust, das dauert auf dem NUC einige Minuten).
4. Optionen setzen: `ha_token` = Long-Lived Access Token (Profil → Sicherheit), `entities` = z. B. `light.wohnzimmer`.
5. Car Thing einmalig per bridgething.com flashen, danach per USB an den NUC stecken, Add-on starten.

## Optionen
| Option | Bedeutung |
|---|---|
| `device_url` | optional, z. B. `ws://10.42.1.2:8892/`; leer = automatische Suche |
| `ha_url` | Standard `http://127.0.0.1:8123` (Add-on läuft im Host-Netzwerk) |
| `ha_token` | Long-Lived Access Token |
| `entities` | Entity-IDs, die auf dem Car Thing erscheinen |
| `activate_home_assistant_app` | HA-App nach Verbindung anzeigen |

## Ungetestet / offene Punkte
- Noch nicht mit echter Hardware getestet; Kompilieren des `ha-agent` wurde getestet, der Docker-Build nicht.
- Ob HA OS das USB-Netzwerk (`uncm*`) automatisch per DHCP konfiguriert, muss am NUC geprüft werden
  (Einstellungen → System → Netzwerk bzw. `ha network info`). Sonst `device_url` setzen / Interface per DHCP anlegen.
- Bluetooth-/Spotify-Funktionen des Handy-Gateways sind nicht enthalten.
