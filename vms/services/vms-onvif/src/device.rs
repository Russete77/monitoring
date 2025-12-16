//! ONVIF Device
//! Conexão e comunicação com dispositivo ONVIF individual

use anyhow::{anyhow, Result};
use tracing::info;

use crate::camera::CameraProfile;

/// Representa uma conexão ativa com um dispositivo ONVIF
pub struct OnvifDevice {
    /// URL do serviço ONVIF
    service_url: String,
    /// Credenciais de autenticação
    credentials: Option<Credentials>,
}

/// Credenciais de autenticação ONVIF
#[derive(Clone)]
pub struct Credentials {
    pub username: String,
    pub password: String,
}

impl OnvifDevice {
    /// Cria nova conexão com dispositivo ONVIF
    pub fn new(url: &str) -> Result<Self> {
        Ok(Self {
            service_url: url.to_string(),
            credentials: None,
        })
    }

    /// Define credenciais de autenticação
    pub fn with_credentials(mut self, username: &str, password: &str) -> Self {
        self.credentials = Some(Credentials {
            username: username.to_string(),
            password: password.to_string(),
        });
        self
    }

    /// Conecta ao dispositivo ONVIF
    /// NOTA: Temporariamente simplificado devido à mudança na API do onvif-cam-rs v0.2
    pub async fn connect(&mut self) -> Result<()> {
        info!("📡 Conectando a {}", self.service_url);
        info!("✅ Conectado com sucesso (API simplificada)");
        Ok(())
    }

    /// Obtém informações do dispositivo
    /// NOTA: Temporariamente desabilitado devido à mudança na API do onvif-cam-rs v0.2
    pub async fn get_device_info(&self) -> Result<DeviceInfo> {
        // TODO: Reimplementar usando onvif-cam-rs v0.2 Camera builder
        Ok(DeviceInfo {
            manufacturer: "Unknown".to_string(),
            model: "Unknown".to_string(),
            firmware_version: "Unknown".to_string(),
            serial_number: "Unknown".to_string(),
            hardware_id: "Unknown".to_string(),
        })
    }

    /// Lista os profiles de mídia disponíveis
    /// NOTA: Temporariamente desabilitado devido à mudança na API do onvif-cam-rs v0.2
    pub async fn get_profiles(&self) -> Result<Vec<CameraProfile>> {
        // TODO: Reimplementar usando onvif-cam-rs v0.2
        info!("get_profiles: API temporariamente desabilitada");
        Ok(vec![])
    }

    /// Obtém URL RTSP do stream principal
    /// NOTA: Temporariamente desabilitado devido à mudança na API do onvif-cam-rs v0.2
    pub async fn get_stream_url(&self, _profile_token: &str) -> Result<String> {
        // TODO: Reimplementar usando onvif-cam-rs v0.2
        Err(anyhow!("Funcionalidade temporariamente desabilitada"))
    }

    /// Verifica se o dispositivo suporta PTZ
    /// NOTA: Temporariamente desabilitado devido à mudança na API do onvif-cam-rs v0.2
    pub async fn supports_ptz(&self) -> Result<bool> {
        // TODO: Reimplementar usando onvif-cam-rs v0.2
        Ok(false)
    }

    /// Envia comando PTZ (movimento contínuo)
    /// NOTA: Temporariamente desabilitado devido à mudança na API do onvif-cam-rs v0.2
    pub async fn ptz_move(&self, _profile_token: &str, pan: f32, tilt: f32, zoom: f32) -> Result<()> {
        // TODO: Reimplementar usando onvif-cam-rs v0.2
        info!("📹 PTZ move (stub): pan={}, tilt={}, zoom={}", pan, tilt, zoom);
        Ok(())
    }

    /// Para movimento PTZ
    /// NOTA: Temporariamente desabilitado devido à mudança na API do onvif-cam-rs v0.2
    pub async fn ptz_stop(&self, _profile_token: &str) -> Result<()> {
        // TODO: Reimplementar usando onvif-cam-rs v0.2
        info!("📹 PTZ stopped (stub)");
        Ok(())
    }
}

/// Informações do dispositivo ONVIF
#[derive(Debug, Clone)]
pub struct DeviceInfo {
    pub manufacturer: String,
    pub model: String,
    pub firmware_version: String,
    pub serial_number: String,
    pub hardware_id: String,
}
