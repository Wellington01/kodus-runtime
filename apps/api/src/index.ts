import { Elysia } from 'elysia'
import { cors } from '@elysiajs/cors'
import { helmet } from '@elysiajs/helmet'
import { telemetry, recordHttpMetrics } from './telemetry'

// Routes
import { eventRoutes } from './routes/events'
import { workflowRoutes } from './routes/workflows'
import { healthRoutes } from './routes/health'
import { authRoutes } from './routes/auth'

const app = new Elysia()
  .use(cors({
    origin: process.env.CORS_ORIGIN || 'http://localhost:5173',
    credentials: true
  }))
  .use(helmet())
  .get('/', () => ({
    name: 'Kodus Runtime API',
    version: '0.1.0',
    description: 'High-performance event processing runtime with OpenTelemetry observability'
  }))

// Request tracking middleware
app.onRequest(({ request, store }) => {
  const span = telemetry.startSpan('http_request', {
    'http.method': request.method,
    'http.url': request.url,
    'http.user_agent': request.headers.get('user-agent') || 'unknown'
  })

  ;(store as any).span = span
  ;(store as any).startTime = Date.now()
})

// Response tracking middleware
app.onAfterResponse(({ store, response }) => {
  const span = (store as any).span
  const startTime = (store as any).startTime
  const duration = Date.now() - startTime

  if (span) {
    span.setAttribute('http.status_code', response.status)
    span.setAttribute('http.duration_ms', duration)

    // Record metrics
    recordHttpMetrics(
      'GET', // TODO: get actual method
      '/', // TODO: get actual path
      response.status,
      duration
    )

    span.end()
  }
})

// Register routes
app.use(authRoutes) // Public routes
app.use(eventRoutes)
app.use(workflowRoutes)
app.use(healthRoutes)

// Global error handler with telemetry
app.onError(({ code, error, set, store }) => {
  const span = (store as any).span

  if (span) {
    span.setStatus({
      code: 2, // ERROR
      message: error.message
    })
    span.setAttribute('error', true)
    span.setAttribute('error.code', code)
    span.setAttribute('error.message', error.message)
    span.end()
  }

  console.error(`Error ${code}: ${error.message}`)

  set.status = code === 'NOT_FOUND' ? 404 :
               code === 'VALIDATION' ? 400 : 500

  return {
    success: false,
    error: error.message,
    timestamp: new Date().toISOString(),
    code
  }
})

// Graceful shutdown
process.on('SIGTERM', async () => {
  console.log('🛑 Shutting down gracefully...')
  await telemetry.shutdown()
  process.exit(0)
})

process.on('SIGINT', async () => {
  console.log('🛑 Shutting down gracefully...')
  await telemetry.shutdown()
  process.exit(0)
})

// Start server
const PORT = process.env.PORT || 3000

app.listen(PORT, () => {
  console.log(`🚀 Kodus Runtime API running on port ${PORT}`)
  console.log(`📊 Health check: http://localhost:${PORT}/health`)
  console.log(`📝 API docs: http://localhost:${PORT}`)
  console.log(`📈 OpenTelemetry: ${process.env.OTEL_EXPORTER_OTLP_ENDPOINT || 'http://localhost:4317'}`)
})

export type App = typeof app
