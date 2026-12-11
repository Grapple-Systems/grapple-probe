// Copyright (c) 2026 Grapple Systems LLC, All rights reserved.
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::shared;
use crate::host;

use wasm_bindgen::prelude::{wasm_bindgen, JsError, JsValue};

/// Install the panic hook to forward panics to the console
#[wasm_bindgen]
pub fn set_panic_hook() {
    console_error_panic_hook::set_once();
}

#[wasm_bindgen]
pub async fn list_probes() -> Result<Vec<String>, JsError> {
    Ok(shared::list_probes().await?)
}

/// Request access to a Grapple Probe via the WebUSB dialog.
#[wasm_bindgen]
pub async fn request_access() -> Result<String, JsError> {
    shared::request_access().await.map_err(|e| match e {
        // `NotFound` means the WebUSB picker returned no device (denied or no match)
        host::Error::Host(host::HostError::NotFound) => JsError::new("no matching probe found"),
        e => JsError::from(e),
    })
}

#[wasm_bindgen]
pub async fn connect(serial_number: &str) -> Result<GrappleProbeSession, JsError> {
    let session = shared::connect(serial_number).await?;
    Ok(GrappleProbeSession { inner: session })
}

#[wasm_bindgen]
pub struct GrappleProbeSession {
    inner: shared::ProbeSession,
}

#[wasm_bindgen]
impl GrappleProbeSession {
    #[wasm_bindgen]
    pub async fn get_firmware_version(&self) -> Result<String, JsError> {
        Ok(self.inner.get_firmware_version().await?)
    }

    #[wasm_bindgen]
    pub async fn get_status(&self) -> Result<JsValue, JsError> {
        let status = self.inner.get_status().await?;
        serde_wasm_bindgen::to_value(&status).map_err(|e| JsError::new(&format!("serialization error: {e}")))
    }

    #[wasm_bindgen]
    pub async fn get_power_config(&self) -> Result<JsValue, JsError> {
        let pc = self.inner.get_power_config().await?;
        serde_wasm_bindgen::to_value(&pc).map_err(|e| JsError::new(&format!("serialization error: {e}")))
    }

    #[wasm_bindgen]
    pub async fn set_power_config(&self, config: &JsValue) -> Result<(), JsError> {
        let pc: host::PowerControl =
            serde_wasm_bindgen::from_value(config.clone())
                .map_err(|e| JsError::new(&format!("deserialization error: {e}")))?;
        self.inner.set_power_config(pc).await?;
        Ok(())
    }
}

impl From<host::Error> for JsError {
    fn from(e: host::Error) -> Self {
        JsError::new(&format!("{:?}", e))
    }
}
