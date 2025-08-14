use opentelemetry_otlp::WithExportConfig;
use tracing_subscriber::prelude::*;

use crate::config::TelemetryConfig;

pub fn init(config: &TelemetryConfig) -> anyhow::Result<()> {
    if !config.enabled {
        return Ok(());
    }

    let tracer = opentelemetry_otlp::new_pipeline()
        .tracing()
        .with_exporter(
            opentelemetry_otlp::new_exporter()
                .http()
                .with_endpoint(&config.endpoint),
        )
        .install_simple()?;

    let registry = tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::from_default_env());

    if config.tracing_enabled {
        registry
            .with(tracing_opentelemetry::layer().with_tracer(tracer))
            .init();
    } else {
        registry.init();
    }

    Ok(())
}