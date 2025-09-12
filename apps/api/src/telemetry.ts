import { trace, metrics, Span, Meter, Counter, Histogram } from '@opentelemetry/api'
import { NodeTracerProvider } from '@opentelemetry/sdk-trace-node'
import { SimpleSpanProcessor } from '@opentelemetry/sdk-trace-base'
import { OTLPTraceExporter } from '@opentelemetry/exporter-otlp-grpc'
import { OTLPMetricExporter } from '@opentelemetry/exporter-otlp-grpc'
import { MeterProvider, PeriodicExportingMetricReader } from '@opentelemetry/sdk-metrics'
import { Resource } from '@opentelemetry/resources'
import { SemanticResourceAttributes } from '@opentelemetry/semantic-conventions'

export class TelemetryService {
  private tracer: any
  private meter: Meter
  private requestCounter: Counter
  private requestDuration: Histogram
  private errorCounter: Counter

  constructor(serviceName: string = 'kodus-api') {
    this.initializeTelemetry(serviceName)
    this.initializeMetrics()
  }

  private initializeTelemetry(serviceName: string) {
    // Setup resource
    const resource = new Resource({
      [SemanticResourceAttributes.SERVICE_NAME]: serviceName,
      [SemanticResourceAttributes.SERVICE_VERSION]: '0.1.0',
    })

    // Setup trace provider
    const traceProvider = new NodeTracerProvider({
      resource,
    })

    // OTLP exporter for traces
    const traceExporter = new OTLPTraceExporter({
      url: process.env.OTEL_EXPORTER_OTLP_ENDPOINT || 'http://localhost:4317',
      headers: {},
    })

    traceProvider.addSpanProcessor(new SimpleSpanProcessor(traceExporter))
    traceProvider.register()

    this.tracer = trace.getTracer(serviceName, '0.1.0')
  }

  private initializeMetrics() {
    // Setup meter provider
    const meterProvider = new MeterProvider({
      resource: new Resource({
        [SemanticResourceAttributes.SERVICE_NAME]: 'kodus-api',
      }),
    })

    // OTLP exporter for metrics
    const metricExporter = new OTLPMetricExporter({
      url: process.env.OTEL_EXPORTER_OTLP_ENDPOINT || 'http://localhost:4317',
    })

    meterProvider.addMetricReader(
      new PeriodicExportingMetricReader({
        exporter: metricExporter,
        exportIntervalMillis: 30000, // Export every 30 seconds
      })
    )

    metrics.setGlobalMeterProvider(meterProvider)
    this.meter = metrics.getMeter('kodus-api', '0.1.0')

    // Initialize metrics
    this.requestCounter = this.meter.createCounter('http_requests_total', {
      description: 'Total number of HTTP requests',
    })

    this.requestDuration = this.meter.createHistogram('http_request_duration_seconds', {
      description: 'Duration of HTTP requests in seconds',
    })

    this.errorCounter = this.meter.createCounter('http_requests_errors_total', {
      description: 'Total number of HTTP request errors',
    })
  }

  // Create a span for request tracking
  startSpan(name: string, attributes: Record<string, string | number | boolean> = {}): Span {
    const span = this.tracer.startSpan(name)

    // Add attributes to span
    Object.entries(attributes).forEach(([key, value]) => {
      span.setAttribute(key, value)
    })

    return span
  }

  // Record HTTP request metrics
  recordHttpRequest(method: string, path: string, statusCode: number, duration: number) {
    const labels = {
      method,
      path,
      status_code: statusCode.toString(),
    }

    this.requestCounter.add(1, labels)
    this.requestDuration.record(duration / 1000, labels) // Convert to seconds

    if (statusCode >= 400) {
      this.errorCounter.add(1, labels)
    }
  }

  // Create middleware for automatic request tracking
  createRequestMiddleware() {
    return (req: any, res: any, next: any) => {
      const startTime = Date.now()
      const span = this.startSpan('http_request', {
        'http.method': req.method,
        'http.url': req.url,
        'http.route': req.route?.path || req.path,
      })

      // Add user ID if available
      if (req.user?.id) {
        span.setAttribute('user.id', req.user.id)
      }

      res.on('finish', () => {
        const duration = Date.now() - startTime

        span.setAttribute('http.status_code', res.statusCode)
        span.setStatus({
          code: res.statusCode >= 400 ? 2 : 1, // ERROR or OK
        })

        this.recordHttpRequest(req.method, req.path, res.statusCode, duration)
        span.end()
      })

      next()
    }
  }

  // Graceful shutdown
  async shutdown(): Promise<void> {
    await Promise.all([
      // Shutdown trace provider
      new Promise<void>((resolve) => {
        const provider = trace.getTracerProvider() as any
        if (provider?.shutdown) {
          provider.shutdown().then(() => resolve())
        } else {
          resolve()
        }
      }),
      // Shutdown meter provider
      new Promise<void>((resolve) => {
        const provider = metrics.getMeterProvider() as any
        if (provider?.shutdown) {
          provider.shutdown().then(() => resolve())
        } else {
          resolve()
        }
      }),
    ])
  }
}

// Global instance
export const telemetry = new TelemetryService()

// Helper functions
export const startSpan = (name: string, attributes: Record<string, string | number | boolean> = {}) => {
  return telemetry.startSpan(name, attributes)
}

export const recordHttpMetrics = (method: string, path: string, statusCode: number, duration: number) => {
  telemetry.recordHttpRequest(method, path, statusCode, duration)
}
