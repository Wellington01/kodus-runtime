use crate::config::{TelemetryConfig, RuntimeConfig};
use opentelemetry::global;
use opentelemetry_sdk::trace::{self, Tracer};
use opentelemetry_sdk::metrics::{self, MeterProvider};
use opentelemetry_otlp::WithExportConfig;
use tracing_subscriber::prelude::*;
use tracing_subscriber::{fmt, EnvFilter};
use tracing_opentelemetry::OpenTelemetryLayer;
use std::time::Duration;

pub fn init(config: &TelemetryConfig, runtime_config: &RuntimeConfig) -> anyhow::Result<()> {
    if !config.enabled {
        return Ok(());
    }

    // Initialize OpenTelemetry
    init_opentelemetry(config)?;

    // Setup tracing with OpenTelemetry
    let filter = EnvFilter::try_from_default_env()
        .or_else(|_| EnvFilter::try_new(&config.service_name))?;

    let registry = tracing_subscriber::registry()
        .with(filter);

    // Add OpenTelemetry layer if tracing is enabled
    let registry = if config.tracing_enabled {
        registry.with(OpenTelemetryLayer::new(get_tracer()))
    } else {
        registry
    };

    // Add console formatting
    registry.with(fmt::layer().json()).init();

    Ok(())
}

fn init_opentelemetry(config: &TelemetryConfig) -> anyhow::Result<()> {
    // Setup OTLP exporter
    let otlp_exporter = opentelemetry_otlp::new_exporter()
        .tonic()
        .with_endpoint(&config.endpoint)
        .with_timeout(Duration::from_secs(3));

    // Setup trace provider
    if config.tracing_enabled {
        let tracer_provider = trace::TracerProvider::builder()
            .with_batch_exporter(otlp_exporter.clone(), opentelemetry_sdk::runtime::Tokio)
            .build();

        global::set_tracer_provider(tracer_provider);
    }

    // Setup metrics provider
    if config.metrics_enabled {
        let meter_provider = MeterProvider::builder()
            .with_reader(
                opentelemetry_sdk::metrics::PeriodicReader::builder(
                    opentelemetry_otlp::new_exporter()
                        .tonic()
                        .with_endpoint(&config.endpoint),
                    opentelemetry_sdk::runtime::Tokio
                )
                .with_interval(Duration::from_secs(30))
                .build()
            )
            .build();

        global::set_meter_provider(meter_provider);
    }

    Ok(())
}

pub fn get_tracer() -> Tracer {
    global::tracer("kodus-runtime")
}

pub fn get_meter() -> opentelemetry::metrics::Meter {
    global::meter("kodus-runtime")
}

/// Create a span for operation tracking
#[macro_export]
macro_rules! trace_operation {
    ($operation:expr) => {
        let span = $crate::telemetry::get_tracer()
            .span_builder($operation)
            .start(&opentelemetry::Context::current());

        let _enter = span.enter();
        span
    };
    ($operation:expr, $($key:expr => $value:expr),* $(,)?) => {
        let mut span = $crate::telemetry::get_tracer()
            .span_builder($operation)
            .start(&opentelemetry::Context::current());

        $(
            span.set_attribute($key, $value);
        )*

        let _enter = span.enter();
        span
    };
}

/// Record a metric
#[macro_export]
macro_rules! record_metric {
    ($name:expr, $value:expr) => {
        $crate::telemetry::get_meter()
            .f64_histogram($name)
            .record($value, &[]);
    };
    ($name:expr, $value:expr, $($key:expr => $value_attr:expr),* $(,)?) => {
        let attributes = vec![
            $(
                opentelemetry::KeyValue::new($key, $value_attr),
            )*
        ];

        $crate::telemetry::get_meter()
            .f64_histogram($name)
            .record($value, &attributes);
    };
}

/// Shutdown telemetry (call on application shutdown)
pub async fn shutdown() -> anyhow::Result<()> {
    opentelemetry::global::shutdown_tracer_provider();
    Ok(())
}
