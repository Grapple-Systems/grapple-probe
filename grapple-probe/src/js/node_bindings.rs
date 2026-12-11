// Copyright (c) 2026 Grapple Systems LLC, All rights reserved.
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::shared;
use crate::host;

use napi::bindgen_prelude::*;

use napi_derive::napi;

#[napi]
pub async fn list_probes() -> Result<Vec<String>> {
    Ok(shared::list_probes().await?)
}

#[napi]
pub async fn connect(serial_number: String) -> Result<GrappleProbeSession> {
    let session = shared::connect(&serial_number)
        .await
        ?;
    Ok(GrappleProbeSession { inner: session })
}

#[napi]
pub struct GrappleProbeSession {
    inner: shared::ProbeSession,
}

#[napi]
impl GrappleProbeSession {
    #[napi]
    pub async fn get_firmware_version(&self) -> Result<String> {
        Ok(self.inner.get_firmware_version().await?)
    }

    #[napi]
    pub async fn get_status(&self) -> Result<host::Status> {
        Ok(self.inner.get_status().await?)
    }

    #[napi]
    pub async fn get_power_config(&self) -> Result<host::PowerControl> {
        Ok(self.inner.get_power_config().await?)
    }

    #[napi]
    pub async fn set_power_config(&self, config: host::PowerControl) -> Result<()> {
        self.inner.set_power_config(config).await?;
        Ok(())
    }
}

impl From<host::Error> for Error {
    fn from(e: host::Error) -> Self {
        Self::from_reason(&format!("{:?}", e))
    }
}
