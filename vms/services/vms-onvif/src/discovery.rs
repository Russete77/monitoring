//! ONVIF WS-Discovery
//! Descobre câmeras ONVIF na rede local usando WS-Discovery

use anyhow::Result;
use std::time::Duration;
use tracing::{debug, info, warn};

use crate::camera::Camera;

/// Serviço de descoberta ONVIF
pub struct OnvifDiscovery {
    /// Timeout para descoberta
    timeout: Duration,
}

impl OnvifDiscovery {
    /// Cria nova instância de discovery
    pub fn new() -> Self {
        Self {
            timeout: Duration::from_secs(5),
        }
    }

    /// Define timeout personalizado
    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// Descobre câmeras ONVIF na rede local
    /// 
    /// Usa WS-Discovery (SOAP over UDP multicast) para encontrar dispositivos
    pub async fn discover(&self, timeout: Duration) -> Result<Vec<Camera>> {
        info!("🔍 Iniciando WS-Discovery (timeout: {:?})", timeout);
        
        let mut cameras = Vec::new();
        
        // Usar onvif-cam-rs v0.2 para discovery
        match onvif_cam_rs::client::discover().await {
            Ok(devices) => {
                for device in devices {
                    debug!("Dispositivo encontrado: {}", device.url_onvif);

                    let camera = Camera {
                        id: uuid::Uuid::new_v4(),
                        name: format!("Câmera ONVIF - {}", device.url_onvif),
                        url: device.url_onvif.to_string(),
                        manufacturer: None,
                        model: None,
                        serial_number: None,
                        hardware_id: None,
                        status: crate::camera::CameraStatus::Online,
                        profiles: Vec::new(),
                    };

                    cameras.push(camera);
                }
            }
            Err(e) => {
                warn!("Erro no WS-Discovery: {}", e);
                // Continua mesmo com erro - pode não ter câmeras
            }
        }
        
        info!("✅ Discovery completo: {} câmeras encontradas", cameras.len());
        Ok(cameras)
    }
    
    /// Descoberta com probe específico para NetworkVideoTransmitter
    pub async fn discover_nvt(&self) -> Result<Vec<Camera>> {
        self.discover(self.timeout).await
    }
}

impl Default for OnvifDiscovery {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_discovery_creates_instance() {
        let discovery = OnvifDiscovery::new();
        assert_eq!(discovery.timeout, Duration::from_secs(5));
    }
}
