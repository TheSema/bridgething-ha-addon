//! Gateway-Agent für das Home-Assistant-Add-on.
//!
//! Findet das per USB angeschlossene Car Thing, verbindet sich als Gateway, installiert/konfiguriert
//! die Home-Assistant-App und hält die Verbindung (inkl. Tunnel für HA-WebSocket) offen.

use std::{env, path::Path, sync::Arc, time::Duration};

use anyhow::{Result, bail};
use bridgething_delivery::{ota::{service::WebappInstallResult, stream::FileSource}, session::DeliverySession};
use bridgething_gateway::RequestFailure;
use bridgething_host_gateway::{chaos::ChaosConfig, init_logging, session};
use libbridgething::gateway::{WebappConfigSet, WebappDocSet, WebappSwitchTo};
use tokio::{net::TcpStream, time::timeout};
use uuid::Uuid;

const PORT: u16 = 8892;

fn var(name: &str) -> Option<String> {
  env::var(name).ok().map(|v| v.trim().to_owned()).filter(|v| !v.is_empty())
}

/// Das Car Thing leitet seine IP aus der Seriennummer ab: 10.42.1.(8n+2), n = 0..31.
async fn discover() -> Option<String> {
  let mut candidates: Vec<String> = vec!["bridgething.local".to_owned()];
  candidates.extend((0..32u8).map(|n| format!("10.42.1.{}", u16::from(n) * 8 + 2)));
  let mut probes = tokio::task::JoinSet::new();
  for host in candidates {
    probes.spawn(async move {
      let ok = matches!(timeout(Duration::from_millis(700), TcpStream::connect((host.as_str(), PORT))).await, Ok(Ok(_)));
      ok.then_some(host)
    });
  }
  while let Some(done) = probes.join_next().await {
    if let Ok(Some(host)) = done {
      return Some(format!("ws://{host}:{PORT}/"));
    }
  }
  None
}

async fn setup(session: &DeliverySession) -> Result<()> {
  let app_id: Option<Uuid> = var("APP_ID").and_then(|s| s.parse().ok());
  let Some(app_id) = app_id else { return Ok(()) };

  let installed = |list: &libbridgething::gateway::WebappList| list.webapps.iter().any(|w| w.id == app_id);
  let list = session.gateway.webapp().list().await.map_err(|e| anyhow::anyhow!("list: {e:?}"))?;

  if !installed(&list) {
    match var("APP_BUNDLE").filter(|p| Path::new(p).exists()) {
      Some(bundle) => match session
        .ota
        .install_webapp(session::DEVICE_ID, Arc::new(FileSource::open(Path::new(&bundle))), None, None)
        .await
      {
        WebappInstallResult::Installed(info) => tracing::info!(name = %info.name, version = %info.version, "App installiert"),
        WebappInstallResult::Failed { reason } => bail!("Installation fehlgeschlagen: {reason}"),
      },
      None => tracing::warn!("Home-Assistant-App ist nicht installiert und es liegt kein Bundle vor"),
    }
  }

  let webapp = session.gateway.webapp();
  if let Some(url) = var("HA_URL") {
    let _ = webapp.config_set(WebappConfigSet { id: app_id, key: "base_url".into(), value: url }).await;
  }
  if let Some(token) = var("HA_TOKEN") {
    let _ = webapp.config_set(WebappConfigSet { id: app_id, key: "token".into(), value: token }).await;
  } else {
    tracing::warn!("Kein ha_token gesetzt: die App auf dem Car Thing kann sich nicht bei Home Assistant anmelden");
  }
  if let Some(entities) = var("ENTITIES") {
    let _ = webapp
      .doc_set(WebappDocSet { id: app_id, key: "selected_entities".into(), value: entities })
      .await;
  }
  if var("ACTIVATE").as_deref() == Some("true") {
    match webapp.switch_to(WebappSwitchTo { id: app_id }).await {
      Ok(_) => tracing::info!("Home-Assistant-App aktiv"),
      Err(RequestFailure::Domain(e)) => tracing::warn!("Umschalten abgelehnt: {e:?}"),
      Err(e) => tracing::warn!("Umschalten fehlgeschlagen: {e:?}"),
    }
  }
  Ok(())
}

#[tokio::main]
async fn main() -> Result<()> {
  init_logging();
  let url = match var("DEVICE_URL") {
    Some(url) => url,
    None => loop {
      tracing::info!("Suche nach dem Car Thing (USB-Netzwerk 10.42.1.x / bridgething.local) ...");
      if let Some(url) = discover().await {
        tracing::info!(%url, "Car Thing gefunden");
        break url;
      }
      tokio::time::sleep(Duration::from_secs(5)).await;
    },
  };
  let session = session::connect(&url, ChaosConfig::default()).await?;
  if let Err(err) = setup(&session).await {
    tracing::error!("Einrichtung: {err:#}");
  }
  tracing::info!("Gateway läuft, warte auf Verbindungsende");
  session.closed().await;
  Ok(())
}
