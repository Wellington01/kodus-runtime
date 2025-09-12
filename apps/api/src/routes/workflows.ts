import { Elysia } from 'elysia'
import { KodusRuntime } from 'kodus_runtime'
import { requireUser } from '@kodus/auth'

const runtime = new KodusRuntime('./data')

export const workflowRoutes = new Elysia({ prefix: '/workflows' })
  .use(requireUser) // Require authentication for all workflow routes

  // POST /workflows - Criar novo workflow
  .post('/', async ({ body, set, user }) => {
    try {
      const { name, description } = body as any

      const workflowId = await runtime.createWorkflow(name, description)

      set.status = 201
      return {
        success: true,
        workflowId,
        message: 'Workflow criado com sucesso'
      }
    } catch (error: any) {
      set.status = 500
      return {
        success: false,
        error: error.message
      }
    }
  })

  // POST /workflows/:workflowId/execute - Executar workflow
  .post('/:workflowId/execute', async ({ params: { workflowId }, body, set, user }) => {
    try {
      const eventData = body as any

      const processedEvent = await runtime.executeWorkflow(workflowId, eventData)

      return {
        success: true,
        processedEvent: {
          id: processedEvent.id,
          source: processedEvent.source,
          priority: processedEvent.priority,
          userId: processedEvent.userId,
          correlationId: processedEvent.correlationId,
          tags: processedEvent.tags,
          timestamp: processedEvent.timestamp,
          retryCount: processedEvent.retryCount,
          payload: JSON.parse(processedEvent.payload.toString())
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
