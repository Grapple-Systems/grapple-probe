// Copyright (c) 2026 Grapple Systems LLC, All rights reserved.
// SPDX-License-Identifier: MIT OR Apache-2.0

use tokio::sync::Mutex;

use crate::host;

pub async fn list_probes() -> Result<Vec<String>, host::Error> {
    let probes = host::GrappleProbe::all().await?;
    Ok(probes
        .filter_map(|probe| probe.get_serial_number().ok().map(String::from))
        .collect())
}

/// Request access to a Grapple Probe via the WebUSB dialog.
#[cfg(feature = "wasm")]
pub async fn request_access() -> Result<String, host::Error> {
    let dev = nusb::request_device(&host::PROBE_SELECTORS)
        .await?
        .ok_or(host::Error::Host(host::HostError::NotFound))?;
    dev.serial_number()
        .map(String::from)
        .ok_or(host::Error::Probe(host::ProbeError::MissingSerial))
}

pub async fn connect(serial_number: &str) -> Result<ProbeSession, host::Error> {
    let probe = host::GrappleProbe::all()
        .await?
        .find(|p| p.get_serial_number().is_ok_and(|s| s == serial_number))
        .ok_or(host::Error::Host(host::HostError::NotFound))?;

    let session = probe.open_cmsis_dap().await?;
    let inner = Mutex::new(session);
    Ok(ProbeSession { inner })
}

pub struct ProbeSession {
    inner: Mutex<host::GrappleProbeSession>,
}

impl ProbeSession {

    pub async fn get_firmware_version(&self) -> Result<String, host::Error> {
        let mut inner = self.inner.lock().await;
        inner.get_firmware_version().await
    }

    pub async fn get_status(&self) -> Result<host::Status, host::Error> {
        let mut inner = self.inner.lock().await;
        inner.get_status().await
    }

    pub async fn get_power_config(&self) -> Result<host::PowerControl, host::Error> {
        let mut inner = self.inner.lock().await;
        inner.get_power_config().await.cloned()
    }

    pub async fn set_power_config(&self, config: host::PowerControl) -> Result<(), host::Error> {
        let mut inner = self.inner.lock().await;
        inner
            .modify_power_config(move |p: &mut host::PowerControl| {
                *p = config.clone();
                true
            })
            .await
    }
}
