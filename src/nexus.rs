//! *Nexus*: el lazo, la conexión. Lo que une a Vestigium con la música, que vive en internet.
//!
//! Comprueba si hay conexión con YouTube. Sin ella no conviene intentar cargar canciones: cada
//! una falla al instante y mpv pasaría a la siguiente hasta agotar la lista. El motor espera a
//! que vuelva y retoma donde iba.

use std::time::Duration;
use tokio::net::{TcpStream, lookup_host};
use tokio::time::timeout;

/// Adónde se llama para saber si hay conexión: el mismo servidor del que salen las canciones.
const HOST: &str = "www.youtube.com:443";
/// Cuánto se espera a la respuesta. Sin red, el nombre ni siquiera se resuelve y la respuesta es
/// inmediata; con una red sin salida a internet, esto evita quedarse colgado.
const TIMEOUT: Duration = Duration::from_secs(3);
/// Cada cuánto se vuelve a mirar mientras no hay conexión.
pub const RETRY: Duration = Duration::from_secs(5);

/// ¿Hay conexión con YouTube? Resuelve el nombre y abre una conexión TCP (sin enviar nada).
pub async fn online() -> bool {
    let attempt = async {
        for addr in lookup_host(HOST).await.ok()? {
            if TcpStream::connect(addr).await.is_ok() {
                return Some(());
            }
        }
        None
    };
    matches!(timeout(TIMEOUT, attempt).await, Ok(Some(())))
}

/// Espera a que haya conexión, como mucho `limit`. Devuelve si la hay.
pub async fn wait_online(limit: Duration) -> bool {
    let deadline = tokio::time::Instant::now() + limit;
    loop {
        if online().await {
            return true;
        }
        if tokio::time::Instant::now() + RETRY > deadline {
            return false;
        }
        tokio::time::sleep(RETRY).await;
    }
}
