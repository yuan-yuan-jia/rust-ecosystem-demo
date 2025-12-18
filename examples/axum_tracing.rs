use std::time::Duration;
use axum::{routing, Router};
use opentelemetry::trace::TracerProvider;
use opentelemetry_otlp::{WithExportConfig, SpanExporter};
use tokio::{net::TcpListener, time::{sleep, Instant}};
use tracing::{debug, info, warn};
use tracing_subscriber::{Layer, fmt, layer::SubscriberExt, util::SubscriberInitExt};
use opentelemetry_sdk::{Resource, runtime, trace::{self, RandomIdGenerator, SdkTracerProvider, Tracer}};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let file_appender = tracing_appender::rolling::daily("/tmp/logs", "ecosystemlog"); 
    let (non_blocking, _guard) = tracing_appender::non_blocking(file_appender);

    let console = fmt::Layer::new()
                    .with_span_events(fmt::format::FmtSpan::CLOSE)
                    .pretty()
                    .with_filter(tracing::level_filters::LevelFilter::DEBUG);

    let file = fmt::Layer::new()
                    .with_writer(non_blocking)
                    .pretty()
                    .with_filter(tracing::level_filters::LevelFilter::INFO);

    let tracer = init_tracer()?;
    // docker run -d -p16686:16686 -p4317:4317  -e COLLECTOR_OTLP_ENABLE=true jaegertracing/all-in-one:1.76.0 
    let opentelemetry = tracing_opentelemetry::layer().with_tracer(tracer);
    tracing_subscriber::registry().with(console).with(file).with(opentelemetry).init();

    let addr = "0.0.0.0:8080";
    let app = Router::new().route("/", routing::get(index_handler));

    let listener = TcpListener::bind(addr).await?;
    info!("Starting server on {}", addr);
    axum::serve(listener, app.into_make_service()).await?;


    Ok(())
}

#[tracing::instrument]
async fn index_handler() -> &'static str {
    debug!("index handler started");
    sleep(Duration::from_millis(10)).await;
    let ret = long_task().await;
    info!(http.status=200, "index handler completed");
    ret
}

#[tracing::instrument]
async fn long_task() -> &'static str {
    let start = Instant::now();
    sleep(Duration::from_millis(112)).await;
    let elapsed = start.elapsed().as_millis() as u64;
    warn!(app.task_duration = elapsed, "task takes too long");

    "Hello, World!"
}

fn init_tracer() -> anyhow::Result<Tracer> {
    let exporter = opentelemetry_otlp::SpanExporter::builder()
                    .with_tonic()
                    .with_endpoint("http://localhost:4317")
                    .build()?;
    let resource = Resource::builder()
                    .with_service_name("axum-tracing")
                    .build();
    
    let provider = SdkTracerProvider::builder()
                    .with_resource(resource)
                    .with_id_generator(RandomIdGenerator::default())
                    .with_span_processor(
                        trace::BatchSpanProcessor::builder(exporter)
                        .build()
                    )
                    .build();
    

    let tracer = provider.tracer("axum-tracing");

    // opentelemetry::global::set_tracer_provider(provider);
    Ok(tracer)

}