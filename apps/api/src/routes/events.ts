import { Elysia } from 'elysia'
import { KodusRuntime } from 'kodus_runtime'
import { requireUser } from '@kodus/auth'

const runtime = new KodusRuntime('./data')

export const eventRoutes = new Elysia({ prefix: '/events' })
  .use(requireUser) // Require authentication for all event routes

  // POST /events - Criar novo evento
  .post('/', async ({ body, set, user }) => {
    const span = telemetry.startSpan('create_event', {
      'event.source': (body as any).source,
      'event.priority': (body as any).priority || 1
    })

    try {
      const startTime = Date.now()
      const {
        payload,
        source,
        priority = 1,
        userId,
        correlationId,
        tags = []
      } = body as any

      span.setAttribute('event.user_id', userId || 'anonymous')
      span.setAttribute('event.correlation_id', correlationId || 'none')

      const eventId = await runtime.persistEventWithMetadata(
        Buffer.from(JSON.stringify(payload)),
        source,
        priority,
        userId,
        correlationId,
        tags
      )

      const duration = Date.now() - startTime
      span.setAttribute('event.id', eventId)
      span.setAttribute('duration_ms', duration)
      span.setStatus({ code: 1 }) // OK

      set.status = 201
      return {
        success: true,
        eventId,
        message: 'Evento persistido com sucesso'
      }
    } catch (error: any) {
      span.setStatus({
        code: 2, // ERROR
        message: error.message
      })
      span.setAttribute('error', true)

      set.status = 500
      return {
        success: false,
        error: error.message
      }
    } finally {
      span.end()
    }
  })

  // GET /events/:source - Buscar eventos por source
  .get('/:source', async ({ params: { source }, set, user }) => {
    try {
      const events = await runtime.findEventsBySource(source)

      return {
        success: true,
        events: events.map(event => ({
          id: event.id,
          source: event.source,
          priority: event.priority,
          userId: event.userId,
          correlationId: event.correlationId,
          tags: event.tags,
          timestamp: event.timestamp,
          retryCount: event.retryCount,
          payload: JSON.parse(event.payload.toString())
        }))
      }
    } catch (error: any) {
      set.status = 500
      return {
        success: false,
        error: error.message
      }
    }
  })

  // GET /events/stats - Estatísticas dos eventos
  .get('/stats', async ({ set, user }) => {
    try {
      const stats = await runtime.getStats()

      return {
        success: true,
        stats: {
          totalEvents: stats.totalEvents,
          treeStats: stats.treeStats
        }
      }
    } catch (error: any) {
      set.status = 500
      return {
        success: false,
        error: error.message
      }
    }
  })
