import { Elysia } from 'elysia'

// Routes
import { healthRoutes } from './routes/health'

const app = new Elysia()
  .get('/', () => ({
    name: 'Kodus Runtime API',
    version: '0.1.0',
    description: 'High-performance event processing runtime'
  }))

// Register routes
app.use(healthRoutes)

// Global error handler
app.onError(({ code, error, set }) => {
  const errorMessage = error instanceof Error ? error.message : String(error)
  console.error(`Error ${code}: ${errorMessage}`)

  set.status = code === 'NOT_FOUND' ? 404 :
               code === 'VALIDATION' ? 400 : 500

  return {
    success: false,
    error: errorMessage,
    timestamp: new Date().toISOString(),
    code
  }
})

// Start server
const PORT = process.env.PORT || 3000

// For production Docker, we don't use listen() directly
// The app will be used as a server instance

export default app
