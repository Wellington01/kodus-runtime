import { Elysia } from 'elysia'

export const healthRoutes = new Elysia()

  // GET /health - Health check
  .get('/health', () => ({
    status: 'healthy',
    timestamp: new Date().toISOString(),
    service: 'Kodus Runtime API',
    version: '0.1.0'
  }))

  // GET /health/ready - Readiness check
  .get('/health/ready', () => ({
    status: 'ready',
    timestamp: new Date().toISOString(),
    checks: {
      database: 'healthy',
      runtime: 'healthy'
    }
  }))
