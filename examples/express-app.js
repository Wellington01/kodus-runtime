const express = require('express');
const { KodusRuntime } = require('../crates/ts-addon');

const app = express();
const port = 3000;

// Middleware
app.use(express.json());

// Inicializar Kodus Runtime
const runtime = new KodusRuntime('./data');

// Rotas da API
app.post('/events', async (req, res) => {
    try {
        const { payload, source, priority = 1, userId, correlationId, tags = [] } = req.body;
        
        const eventId = await runtime.persistEventWithMetadata(
            Buffer.from(JSON.stringify(payload)),
            source,
            priority,
            userId,
            correlationId,
            tags
        );
        
        res.json({
            success: true,
            eventId,
            message: 'Evento persistido com sucesso'
        });
    } catch (error) {
        res.status(500).json({
            success: false,
            error: error.message
        });
    }
});

app.get('/events/:source', async (req, res) => {
    try {
        const { source } = req.params;
        const events = await runtime.findEventsBySource(source);
        
        res.json({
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
        });
    } catch (error) {
        res.status(500).json({
            success: false,
            error: error.message
        });
    }
});

app.get('/stats', async (req, res) => {
    try {
        const stats = await runtime.getStats();
        
        res.json({
            success: true,
            stats: {
                totalEvents: stats.totalEvents,
                treeStats: stats.treeStats
            }
        });
    } catch (error) {
        res.status(500).json({
            success: false,
            error: error.message
        });
    }
});

app.post('/workflows', async (req, res) => {
    try {
        const { name, description } = req.body;
        
        const workflowId = await runtime.createWorkflow(name, description);
        
        res.json({
            success: true,
            workflowId,
            message: 'Workflow criado com sucesso'
        });
    } catch (error) {
        res.status(500).json({
            success: false,
            error: error.message
        });
    }
});

app.post('/workflows/:workflowId/execute', async (req, res) => {
    try {
        const { workflowId } = req.params;
        const eventData = req.body;
        
        const processedEvent = await runtime.executeWorkflow(workflowId, eventData);
        
        res.json({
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
        });
    } catch (error) {
        res.status(500).json({
            success: false,
            error: error.message
        });
    }
});

// Rota de health check
app.get('/health', (req, res) => {
    res.json({
        status: 'healthy',
        timestamp: new Date().toISOString(),
        service: 'Kodus Runtime API'
    });
});

// Iniciar servidor
app.listen(port, () => {
    console.log(`🚀 Servidor Kodus Runtime rodando na porta ${port}`);
    console.log(`📊 Health check: http://localhost:${port}/health`);
    console.log(`📝 API de eventos: http://localhost:${port}/events`);
    console.log(`🔍 Buscar eventos: http://localhost:${port}/events/:source`);
    console.log(`📊 Estatísticas: http://localhost:${port}/stats`);
    console.log(`🔄 Workflows: http://localhost:${port}/workflows`);
});

module.exports = app; 